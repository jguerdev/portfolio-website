use crate::models::{Profile, Skill, SocialLink};

/// Returns the static portfolio profile content served by `GET /api/profile`.
pub fn default_profile() -> Profile {
    let short_bio = "Software engineer and computer science student at Florida International University. I work mostly in C++ and Rust on systems projects such as real-time event processing and networked voice chat, and I also build backend and cloud services.";
    let bio = "I'm a software engineer studying computer science at Florida International University. Most of my personal projects are systems programs written in C++ and, more recently, Rust.\n\nOne is an event processing engine that parses the World of Warcraft combat log and tracks fights with a real-time state machine, which drives spoken callouts through a Discord bot. I wrote it in C++23, tested it with GoogleTest, and used perf and flame graphs to find changes that cut allocations by 40%. I have since rewritten it in Rust. Another is a chat application that sends text over TCP and Opus-encoded voice over UDP, with SQLite for storage.\n\nI also work on backend and web software. I built a serverless AWS application in Python that sends alerts when tracked players enter a game, and I continued developing Live Sound Radar, a sound detection project that started with a three-person team at ShellHacks. For a local auto repair shop, I built a web application with an online store and appointment requests.";

    Profile {
        name: "Javier Guerra".to_owned(),
        title: "Software Engineer".to_owned(),
        email: "guerrajavierswe@att.net".to_owned(),
        location: "United States".to_owned(),
        bio: bio.to_owned(),
        short_bio: short_bio.to_owned(),
        skills: vec![
            Skill {
                category: "Systems & Languages".to_owned(),
                items: vec![
                    "C++".to_owned(),
                    "Rust".to_owned(),
                    "C".to_owned(),
                    "Python".to_owned(),
                    "TypeScript".to_owned(),
                ],
            },
            Skill {
                category: "Backend & Networking".to_owned(),
                items: vec![
                    "TCP & UDP".to_owned(),
                    "Axum".to_owned(),
                    "Tokio".to_owned(),
                    "FastAPI".to_owned(),
                    "REST & GraphQL APIs".to_owned(),
                    "SQLite".to_owned(),
                ],
            },
            Skill {
                category: "Tooling & Infrastructure".to_owned(),
                items: vec![
                    "Linux".to_owned(),
                    "perf & FlameGraph".to_owned(),
                    "GoogleTest".to_owned(),
                    "CMake".to_owned(),
                    "Cargo".to_owned(),
                    "Docker".to_owned(),
                    "AWS".to_owned(),
                    "Git".to_owned(),
                    "React".to_owned(),
                ],
            },
        ],
        social_links: vec![
            SocialLink {
                name: "GitHub".to_owned(),
                url: "https://github.com/jguerdev".to_owned(),
                icon: "github".to_owned(),
            },
            SocialLink {
                name: "LinkedIn".to_owned(),
                url: "https://www.linkedin.com/in/javierguerradevelop/".to_owned(),
                icon: "linkedin".to_owned(),
            },
        ],
        experience: Vec::new(),
        education: Vec::new(),
    }
}
