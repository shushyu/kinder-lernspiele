//! Gemeinsamer Code der drei Programme. Nur über Features einbinden, was gebraucht wird:
//! `seite`, `ton`, `egui`. Zufall und Pfade sind immer dabei und kommen ohne egui aus.

pub mod pfade;
pub mod schrift;
#[cfg(feature = "seite")]
pub mod seite;
#[cfg(feature = "ton")]
pub mod ton;
pub mod zufall;
