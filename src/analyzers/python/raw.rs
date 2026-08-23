#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Module {
    loc: usize,
    lloc: usize,
    sloc: usize,
    comments: usize,
    multi: usize,
    blank: usize,
    single_comments: usize,
}

impl Module {
    pub const fn new(
        loc: usize,
        lloc: usize,
        sloc: usize,
        comments: usize,
        multi: usize,
        blank: usize,
        single_comments: usize,
    ) -> Self {
        Self {
            loc,
            lloc,
            sloc,
            comments,
            multi,
            blank,
            single_comments,
        }
    }

    pub const fn loc(&self) -> usize {
        self.loc
    }

    pub const fn lloc(&self) -> usize {
        self.lloc
    }

    pub const fn sloc(&self) -> usize {
        self.sloc
    }

    pub const fn comments(&self) -> usize {
        self.comments
    }

    pub const fn multi(&self) -> usize {
        self.multi
    }

    pub const fn blank(&self) -> usize {
        self.blank
    }

    pub const fn single_comments(&self) -> usize {
        self.single_comments
    }

    pub const fn as_tuple(&self) -> (usize, usize, usize, usize, usize, usize, usize) {
        (
            self.loc,
            self.lloc,
            self.sloc,
            self.comments,
            self.multi,
            self.blank,
            self.single_comments,
        )
    }
}
