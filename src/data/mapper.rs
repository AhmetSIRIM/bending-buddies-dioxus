pub trait BendingBuddyMapper<Input, Output> {
    fn map(&self, input: Option<Input>) -> Output;
}

pub trait BendingBuddyUiDataMapper<Input, Output>:
    BendingBuddyMapper<Vec<Input>, Vec<Output>>
{
}
