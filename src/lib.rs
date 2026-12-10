//! Initial domain model; not an authentication implementation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticipantKind { Human, Agent }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Authority { Observe, Speak, RequestApproval }
pub fn may_speak(kind: ParticipantKind, authority: Authority) -> bool {
    kind == ParticipantKind::Human || authority == Authority::Speak
}
#[cfg(test)]
mod tests {
 use super::*;
 #[test] fn observer_cannot_speak() { assert!(!may_speak(ParticipantKind::Agent, Authority::Observe)); }
 #[test] fn approval_is_not_permission() { assert!(!may_speak(ParticipantKind::Agent, Authority::RequestApproval)); }
 #[test] fn delegated_speaker() { assert!(may_speak(ParticipantKind::Agent, Authority::Speak)); }
}
