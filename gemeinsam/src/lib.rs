//! Gemeinsamer Code der drei Programme. Nur über Features einbinden, was gebraucht wird:
//! `seite`, `ton`, `egui` (Schrift, Bausteine der Oberfläche). Zufall und Pfade sind immer dabei und kommen ohne egui aus.

#[cfg(feature = "egui")]
pub mod bausteine;
pub mod pfade;
pub mod schrift;
#[cfg(feature = "seite")]
pub mod seite;
#[cfg(feature = "ton")]
pub mod ton;
pub mod zufall;
