use crate::models::{Job, Profile, School, Skill, SocialLink};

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
                url: "https://www.linkedin.com/in/jguerdev".to_owned(),
                icon: "linkedin".to_owned(),
            },
        ],
        experience: vec![Job {
            company: "Pastoriza Auto Repair".to_owned(),
            position: "Software Engineer".to_owned(),
            start_date: "Nov 2025".to_owned(),
            end_date: "Feb 2026".to_owned(),
            description: "Built a web application for a local auto repair shop in Miami, FL, using TypeScript, React, HTML, and CSS.".to_owned(),
            highlights: vec![
                "Worked with the business owner to plan and build the application, which increased customer engagement and exposure for the shop.".to_owned(),
                "Developed an online store for selling excess parts, reducing storage costs and increasing profits.".to_owned(),
                "Added an appointments feature that lets customers describe their vehicle's problem up front so the mechanic can give an accurate quote.".to_owned(),
                "Gathered feedback from customers and used it to improve the application.".to_owned(),
            ],
        }],
        education: vec![
            School {
                institution: "Florida International University".to_owned(),
                degree: "Bachelor of Arts".to_owned(),
                field: "Computer Science".to_owned(),
                start_year: "2026".to_owned(),
                end_year: "2028 (expected)".to_owned(),
            },
            School {
                institution: "Miami Dade College".to_owned(),
                degree: "Associate in Arts".to_owned(),
                field: "Biology".to_owned(),
                start_year: "2017".to_owned(),
                end_year: "2020".to_owned(),
            },
        ],
    }
}
