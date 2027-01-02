//! A model of the store's rules of exchange and floors: three clones that call the core's own functions, over a
//! network that loses, repeats and reorders messages, with links cut, clones stopped and one disk restored from an
//! older copy. Nothing ships it.
//!
//! Stateright's actor network can lose, repeat and reorder messages, but its actors cannot express a disk replaced by
//! an older copy or one cut link, so the network is explicit state of a plain Stateright model ([`check`]).
//!
//! What is checked in every reachable state is [`world::World::violation`].
pub mod check;
pub mod component;
pub mod fault;
pub mod world;
