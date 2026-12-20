use std::future::Future;

use crate::data::NetworkResponseState;
use crate::domain::entity::BendingBuddyEntity;

/// Each request emits `Loading` through `emit`, then `Success` or `Error`.
pub trait BendingBuddyRepository {
    fn get_all_bending_buddies<'a>(
        &'a self,
        emit: &'a mut dyn FnMut(NetworkResponseState<Vec<BendingBuddyEntity>>),
    ) -> impl Future<Output = ()> + 'a;

    fn get_bending_buddy_by_name<'a>(
        &'a self,
        bending_buddy_name: &'a str,
        emit: &'a mut dyn FnMut(NetworkResponseState<Vec<BendingBuddyEntity>>),
    ) -> impl Future<Output = ()> + 'a;
}
