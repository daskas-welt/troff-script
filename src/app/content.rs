#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Link {
    pub label: &'static str,
    pub address: &'static str,
    pub target: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    Blank,
    Heading(&'static str),
    Para(&'static str),
    Link(Link),
    Version,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Page {
    pub title: &'static str,
    pub blocks: &'static [Block],
}

impl Page {
    pub fn links(&self) -> impl Iterator<Item = Link> + '_ {
        self.blocks.iter().filter_map(|block| match block {
            Block::Link(link) => Some(*link),
            _ => None,
        })
    }

    pub fn link_count(&self) -> usize {
        self.links().count()
    }

    pub fn link_at(&self, index: usize) -> Option<Link> {
        self.links().nth(index)
    }
}

pub const ABOUT: Page = Page {
    title: "About",
    blocks: &[
        Block::Blank,
        Block::Para(
            "troffscript is a keyboard-first screenplay editor for the terminal. Write your script as blocks — scene headings, action, characters, dialogue — and export a layout-accurate PDF in the standard screenplay format.",
        ),
        Block::Blank,
        Block::Para("Its typesetting engine is troff."),
        Block::Link(Link {
            label: "",
            address: "https://troff.org/",
            target: "https://troff.org/",
        }),
        Block::Blank,
        Block::Para("Developed by Andreas Daskalopoulos."),
        Block::Blank,
        Block::Version,
        Block::Blank,
    ],
};

pub const DEVELOPER: Page = Page {
    title: "Developer",
    blocks: &[
        Block::Blank,
        Block::Heading("Andreas Daskalopoulos"),
        Block::Blank,
        Block::Heading("Background"),
        Block::Para("I have been working as a software engineer for over 20 years, currently as a Senior Software Engineer at Yodiwo. My career has taken me through several companies - Velti, Citrix, Bytemobile, and others - where I have worked across different tech stacks and domains."),
        Block::Blank,
        Block::Heading("Technical focus"),
        Block::Para("I studied Mechanical Engineering, but I was always a software enthusiast. I later earned an MSc in Computation from UMIST in the UK. My technical work spans .NET/C#, JavaScript/TypeScript, React, Android, Node.js, and databases (SQL, MongoDB). I am fluent in Greek and English."),
        Block::Blank,
        Block::Heading("Beyond code"),
        Block::Para("My favorite music artist is Aphex Twin, my favorite movie is Dune (well… I am not entirely sure). As for my preferred book, it would be JRR Tolkien's masterpiece, The Silmarillion. As a personal motto, I live by the words \"Bilbo Baggins lives!\""),
        Block::Blank,
        Block::Heading("Contact"),
        Block::Link(Link {
            label: "Visit LinkedIn",
            address: "https://www.linkedin.com/in/andreas-daskalopoulos-b65815425/",
            target: "https://www.linkedin.com/in/andreas-daskalopoulos-b65815425/",
        }),
        Block::Link(Link {
            label: "Visit developer website",
            address: "https://daskas-welt.github.io/",
            target: "https://daskas-welt.github.io/",
        }),
        Block::Link(Link {
            label: "Contact Andreas",
            address: "mcaibad2@gmail.com",
            target: "mailto:mcaibad2@gmail.com",
        }),
        Block::Blank,
    ],
};
