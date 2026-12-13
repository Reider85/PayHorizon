#![forbid(unsafe_code)]

//! `ph_chain` — эталонная реализация канонического wire-формата v1 PayHorizon.
//!
//! Источник истины — `docs/SPEC/wire-format-v1.md`. Модуль `wire` кодирует и
//! декодирует транзакции (`PHX1`) и witness-подтверждения (`PHW1`) без float,
//! локального времени, случайности и map-порядков.

pub mod wire;

pub use wire::{
    AlgId, BeaconSource, CommitteeClass, Extension, NonceCheck, NonceLedger, Transaction,
    WireError, WitnessConfirmation,
};
