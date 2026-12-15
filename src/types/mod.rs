// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
//! Type definitions for AlephTX

pub mod events;

pub use events::{
    EventType, OrderCanceledV2Params, OrderCreatedV2Params, OrderFilledV1Params,
    OrderFilledV2Params, ShmPrivateEvent, ShmPrivateEventV2,
};
