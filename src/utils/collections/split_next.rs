

pub trait SplitFirstIter: Iterator + Sized {
    fn split_first(mut self) -> Option<(Self::Item, Self)> {
        self.next().map(|first| (first, self))
    }
}

impl<I: Iterator> SplitFirstIter for I {}