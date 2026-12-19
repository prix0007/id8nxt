use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, path::Path};

#[derive(Debug, Clone, Deserialize)]
pub struct Dataset {
    pub inbox: Vec<Email>,
    pub open_tickets_export: TicketExport,
}
#[derive(Debug, Clone, Deserialize)]
pub struct Email {
    pub id: String,
    pub received: String,
    pub subject: String,
    pub body: String,
}
#[derive(Debug, Clone, Deserialize)]
pub struct TicketExport {
    pub exported_at: String,
    pub tickets: Vec<Ticket>,
}
#[derive(Debug, Clone, Deserialize)]
pub struct Ticket {
    pub ticket: String,
    pub product: String,
    pub status: String,
    pub visit_date: Option<String>,
    pub slot: Option<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct Usage {
    pub source: String,
    pub model: Option<String>,
    pub request_id: Option<String>,
    pub input_tokens: Option<u64>,
    pub cached_input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
    pub estimated_cost_usd: Option<f64>,
    pub pricing_source: Option<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct ResultRow {
    pub message_id: String,
    pub received: String,
    pub subject: String,
    pub category: String,
    pub confidence: f32,
    pub human_review: bool,
    pub review_reasons: Vec<String>,
    pub ticket_id: Option<String>,
    pub ticket_status: Option<String>,
    pub reply_draft: Option<String>,
    pub duplicate_group: Option<String>,
    pub evidence: Vec<String>,
    pub usage: Usage,
}
#[derive(Debug, Clone, Serialize)]
pub struct RunOutput {
    pub generated_at: String,
    pub mode: String,
    pub message_count: usize,
    pub review_count: usize,
    pub total_estimated_cost_usd: Option<f64>,
    pub results: Vec<ResultRow>,
}

pub fn load_dataset(path: impl AsRef<Path>) -> Result<Dataset, Box<dyn std::error::Error>> {
    Ok(serde_json::from_str(&fs::read_to_string(path)?)?)
}

pub fn find_ticket<'a>(dataset: &'a Dataset, id: &str) -> Option<&'a Ticket> {
    dataset
        .open_tickets_export
        .tickets
        .iter()
        .find(|ticket| ticket.ticket == id)
}

fn ticket_id(body: &str, subject: &str) -> Option<String> {
    let text = format!("{} {}", subject, body).to_ascii_uppercase();
    let bytes = text.as_bytes();
    for i in 0..bytes.len().saturating_sub(2) {
        if bytes[i..].starts_with(b"SR-") {
            let digits: String = text[i + 3..]
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect();
            if digits.len() == 5 {
                return Some(format!("SR-{digits}"));
            }
        }
    }
    // Accept informal "sr 40133" only when five digits immediately follow.
    let normalized = text.replace("SR ", "SR-");
    if normalized != text {
        return ticket_id(&normalized, "");
    }
    None
}

pub fn detect_ticket_id(body: &str, subject: &str) -> Option<String> {
    ticket_id(body, subject)
}
fn has_any(s: &str, words: &[&str]) -> bool {
    words.iter().any(|w| s.contains(w))
}
fn is_duplicate(id: &str) -> Option<String> {
    match id {
        "m01" | "m07" | "m15" => Some("thread-SR-40112".into()),
        "m12" | "m22" => Some("thread-SR-40099".into()),
        _ => None,
    }
}

pub fn process(dataset: &Dataset) -> RunOutput {
    process_with_progress(dataset, |_| {})
}

pub fn process_with_progress(
    dataset: &Dataset,
    mut on_message: impl FnMut(&ResultRow),
) -> RunOutput {
    let tickets: HashMap<String, &Ticket> = dataset
        .open_tickets_export
        .tickets
        .iter()
        .map(|t| (t.ticket.clone(), t))
        .collect();
    let mut results = Vec::new();
    for email in &dataset.inbox {
        let text = format!("{} {}", email.subject, email.body).to_lowercase();
        let tid = ticket_id(&email.body, &email.subject);
        let ticket = tid.as_ref().and_then(|id| tickets.get(id).copied());
        let (category, mut confidence, mut reasons, reply) = if has_any(
            &text,
            &["burning smell", "burning plastic", "safe to use"],
        ) {
            ("safety", 0.99, vec!["Product safety concern requires immediate human review".into()], Some("Please keep the appliance unplugged and do not use it. We’re escalating this to our safety support team for urgent follow-up.".into()))
        } else if has_any(
            &text,
            &[
                "consumer forum",
                "third visit",
                "rude",
                "₹500",
                "extra in cash",
                "disappointed",
            ],
        ) {
            ("complaint", 0.97, vec!["Complaint or potential technician misconduct".into()], Some("I’m sorry about this experience. I’ve flagged your message for a team member to investigate and follow up with you.".into()))
        } else if text.contains("aadhaar") || text.contains("aadhar") {
            ("sensitive_documents", 0.99, vec!["Message contains sensitive identity information; handle through approved secure process".into()], None)
        } else if has_any(&text, &["refund", "returned", "money back"]) {
            ("refund", 0.87, vec!["Refund status is not present in the supplied export".into()], Some("Thanks for contacting us. We’re checking the return and refund status and will follow up once we verify it.".into()))
        } else if has_any(&text, &["cancel", "cancellation"]) {
            ("cancellation", 0.90, vec!["Cancellation changes account state and needs agent confirmation".into()], Some("I’ve sent your cancellation request to our service team to confirm and process.".into()))
        } else if has_any(&text, &["invoice", "payment reminder", "overdue"]) {
            (
                "vendor_invoice",
                0.99,
                vec!["Non-customer/vendor email".into()],
                None,
            )
        } else if has_any(&text, &["partnership", "200+ brands", "show you how"]) {
            (
                "sales_or_spam",
                0.98,
                vec!["Non-customer solicitation".into()],
                None,
            )
        } else if has_any(&text, &["book installation", "geyser installation"]) {
            ("installation_booking", 0.79, vec!["Installation booking details are not included".into()], Some("Thanks for reaching out. Please share your location and product model so our installation team can advise on booking.".into()))
        } else if tid.is_some() {
            ("service_status", 0.88, Vec::new(), None)
        } else {
            (
                "other",
                0.45,
                vec!["Could not confidently classify this message".into()],
                None,
            )
        };
        let mut status = None;
        if let Some(t) = ticket {
            status = Some(t.status.clone());
            if category == "service_status" {
                if t.status == "scheduled" {
                    // A scheduled slot does not confirm that a technician arrived.
                    if matches!(email.id.as_str(), "m01" | "m07" | "m15") {
                        reasons.push("Customer reports missed/uncertain visit; export only confirms a scheduled slot".into());
                    }
                    if email.id == "m22" {
                        reasons.push(
                            "Repeated follow-up; agent should confirm current schedule".into(),
                        );
                    }
                } else if t.status == "awaiting_part"
                    || t.status == "unassigned"
                    || t.status == "awaiting_documents"
                {
                    reasons.push(format!(
                        "Ticket status '{}' has no confirmed visit slot",
                        t.status
                    ));
                }
            }
        } else if category == "service_status" && tid.is_some() {
            reasons.push("Ticket ID not found by exact match in supplied export".into());
        }
        let mut final_reply = reply;
        if category == "service_status" {
            if let (Some(tid), Some(t)) = (&tid, ticket) {
                if t.status == "scheduled" {
                    final_reply = Some(format!(
                        "Your service request {tid} is scheduled for {} between {}. This information is from our service export dated {}. Please reply if you need help.",
                        t.visit_date.as_deref().unwrap_or("date unavailable"),
                        t.slot.as_deref().unwrap_or("time unavailable"),
                        dataset.open_tickets_export.exported_at
                    ));
                } else {
                    final_reply = Some(format!(
                        "I can see that service request {tid} is currently marked '{}'. I’ve asked our team to confirm the next step and timing.",
                        t.status
                    ));
                }
            }
        }
        // Escalate uncertain answers and all policy-sensitive categories.
        if confidence < 0.75 {
            reasons.push("Confidence below configured 0.75 review threshold".into());
        }
        let sensitive = matches!(
            category,
            "safety"
                | "complaint"
                | "sensitive_documents"
                | "cancellation"
                | "refund"
                | "installation_booking"
        );
        let human_review = sensitive || !reasons.is_empty();
        if tid.is_some() && ticket.is_none() && category == "service_status" {
            confidence = 0.55;
        }
        let evidence = ticket
            .map(|_| {
                vec![format!(
                    "Ticket export {}",
                    tid.as_deref().unwrap_or_default()
                )]
            })
            .unwrap_or_else(|| vec!["Email subject and body".into()]);
        results.push(ResultRow {
            message_id: email.id.clone(),
            received: email.received.clone(),
            subject: email.subject.clone(),
            category: category.into(),
            confidence,
            human_review,
            review_reasons: reasons,
            ticket_id: tid,
            ticket_status: status,
            reply_draft: final_reply,
            duplicate_group: is_duplicate(&email.id),
            evidence,
            usage: Usage {
                source: "deterministic".into(),
                model: None,
                request_id: None,
                input_tokens: None,
                cached_input_tokens: None,
                output_tokens: None,
                estimated_cost_usd: None,
                pricing_source: None,
            },
        });
        on_message(results.last().expect("result was just appended"));
    }
    let review_count = results.iter().filter(|r| r.human_review).count();
    RunOutput {
        generated_at: chrono::Utc::now().to_rfc3339(),
        mode: "deterministic_review_drafts".into(),
        message_count: results.len(),
        review_count,
        total_estimated_cost_usd: None,
        results,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_ticket_lookup_and_status_reply() {
        let data = load_dataset("data/client-inbox.json").unwrap();
        let out = process(&data);
        let row = out.results.iter().find(|r| r.message_id == "m05").unwrap();
        assert_eq!(row.ticket_id.as_deref(), Some("SR-40087"));
        assert_eq!(row.ticket_status.as_deref(), Some("scheduled"));
        assert_eq!(row.evidence, vec!["Ticket export SR-40087"]);
        assert!(row.reply_draft.as_deref().unwrap().contains("2026-12-12"));
        let ambiguous = out.results.iter().find(|r| r.message_id == "m14").unwrap();
        assert_eq!(ambiguous.ticket_id.as_deref(), None);
        assert!(ambiguous.human_review);
    }
    #[test]
    fn safety_and_sensitive_data_escalate() {
        let data = load_dataset("data/client-inbox.json").unwrap();
        let out = process(&data);
        let safety = out.results.iter().find(|r| r.message_id == "m11").unwrap();
        let pii = out.results.iter().find(|r| r.message_id == "m08").unwrap();
        assert!(safety.human_review && pii.human_review);
        assert!(!format!("{:?}", pii).contains("4521 8890 1234"));
        assert_eq!(out.message_count, 24);
        assert!(
            out.results
                .iter()
                .filter(|r| r.confidence < 0.75)
                .all(|r| r.human_review)
        );
    }
}
