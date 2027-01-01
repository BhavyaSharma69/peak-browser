//! The tour for new people: how tabs work, and how to move around YouTube.
//! Small drawings that move by CSS alone, because Peak's own pages run no scripts.

const CURSOR: &str = "<svg viewBox=\"0 0 19 25\"><path d=\"M2 2v17l4.4-4 3 7 3.4-1.5-3-6.7H16z\"/></svg>";
const LINES: &str = "<u></u><u></u><u></u><u></u><u></u>";
const HOME: &str = "<div class=home><u class=c1></u><u class=c2></u><u class=c3></u><u class=c4></u><u class=c5></u><u class=c6></u></div>";
const WAVE: &str = "<span class=wave><u></u><u></u><u></u></span>";

/// A small browser window: its tabs, what is on the page, and what lies outside.
fn window(tabs: &str, screen: &str, more: &str) -> String {
    format!("<div class=win aria-hidden=true><div class=box><div class=tb>{tabs}</div><div class=scr>{screen}</div></div>{more}</div>")
}
fn cursor(way: &str) -> String {
    format!("<div class=\"cur {way}\">{CURSOR}</div>")
}
fn pad(way: &str) -> String {
    let arrow = if way == "m-right" { "M4 5h52M50 1l6 4-6 4" } else { "M56 5H4M10 1 4 5l6 4" };
    format!("<div class=pad><svg viewBox=\"0 0 60 10\"><path d=\"{arrow}\"/></svg><b class={way}></b></div>")
}

struct Step {
    title: &'static str,
    text: &'static str,
    also: &'static str,
    demo: String,
}

fn steps(win: bool) -> Vec<Step> {
    let cmd = if win { "Ctrl" } else { "⌘" };
    let yt = |badge: &str| format!("<span class=\"yt on\"><i></i>YouTube{badge}</span><span><i></i>Notes</span>");
    let mut list = vec![
        Step {
            title: "Tabs take naps",
            text: "Leave a tab alone for 5 minutes and it falls asleep, which gives its memory back. A small moon marks it. Click it and it loads again.",
            also: "Tabs that play sound or hold something you typed stay awake.",
            demo: window(
                "<span class=\"on m-before\"><i></i>Notes</span><span class=m-sleep><i></i>News<span class=\"moon m-moon\"></span></span><span><i></i>Maps</span><span class=m-after style=\"left:0\"><i></i>Notes</span><span class=\"on m-after\" style=\"left:33%\"><i></i>News</span>",
                &format!("<div class=ln>{LINES}</div><div class=\"home m-after\"><u class=c6></u><u class=c3></u><u class=c1></u></div><div class=\"tag m-five\">5 minutes later</div>"),
                &cursor("m-to-tab2"),
            ),
        },
        Step {
            title: "Links wait under their tab",
            text: "A link to another website opens under the tab you clicked it in, so the bar doesn't fill up. The number counts what is under there.",
            also: "Point at the tab to see the list. Click one to go to it.",
            demo: window(
                "<span class=on><i></i>Forum<em class=m-late>1</em></span><span><i></i>Notes</span>",
                "<div class=ln><u></u><u></u><u></u><u class=a></u><u></u></div>",
                &format!("<div class=\"step m-two\" style=\"top:40px\"><i></i>The article</div>{}", cursor("m-to-link")),
            ),
        },
        Step {
            title: "Line up your videos",
            text: "On YouTube, ⌘-click a video to add it to the queue. It waits under the YouTube tab without loading, and plays when the one before it ends.",
            also: "A normal click plays it right away, without the comments and suggestions.",
            demo: window(
                &yt("<em class=m-late>1</em><em class=m-two>2</em>"),
                &format!("{HOME}<div class=\"tag m-late\" style=\"top:auto!important;bottom:14px!important\">Up next</div>"),
                &format!("<div class=\"key m m-hold\">{cmd}</div>{}", cursor("m-to-vids")),
            ),
        },
        Step {
            title: "Lost the video? Click the YouTube tab",
            text: "From anywhere, it takes you to the video that is playing. Click it again for the YouTube home page.",
            also: "The video doesn't stop for either of them.",
            demo: window(
                &format!("<span class=on><i></i>Notes</span><span class=yt><i></i>YouTube{WAVE}</span><span class=m-click1><i></i>Notes</span><span class=\"yt on m-click1\" style=\"left:33%\"><i></i>YouTube{WAVE}</span>")
                    .replace("<span class=m-click1>", "<span class=m-click1 style=\"left:0;background:var(--strip)\">"),
                &format!("<div class=ln>{LINES}</div><div class=\"vid c1 m-click1\"></div>{}", HOME.replace("class=home", "class=\"home m-click2\"")),
                &cursor("m-to-yt"),
            ),
        },
    ];
    let lists = Step {
        title: "Swipe through search results",
        text: if win {
            "Open a result, then slide two fingers to the left on the touchpad for the next one. Slide to the right to get back to the list."
        } else {
            "Open a result, then slide two fingers to the left for the next one. Slide to the right to get back to the list."
        },
        also: "Works with Google, Reddit, Amazon, Hacker News, arXiv and more. On a list or a long article, it goes to the next page.",
        demo: window(
            "<span class=on><i></i>Search<em>1</em></span><span><i></i>Notes</span>",
            &format!("<div class=ln>{LINES}</div><div class=\"ln m-in\"><u class=a style=\"height:15px\"></u><u></u><u></u><u></u><u></u></div><div class=\"tag m-late\" style=\"top:auto!important;bottom:14px!important\">Result 2 of 10</div>"),
            &pad("m-left"),
        ),
    };
    if win {
        list.push(Step {
            title: "Close videos one at a time",
            text: "The × on the YouTube tab closes one video, and the ones you have watched go first. Ctrl-click the × to close them all.",
            also: "On a touchpad, swipe back for the YouTube home page and forward for the next video. Space plays it instead of the other. Ctrl and swipe back closes it.",
            demo: window(
                "<span class=\"yt on\" style=\"width:64%\"><i></i>YouTube<em style=\"right:38px\">3</em><em class=m-less style=\"right:38px\">2</em><svg viewBox=\"0 0 10 10\" style=\"position:absolute;right:14px;top:10px;width:10px;stroke:var(--fg)\"><path d=\"M1 1l8 8M9 1 1 9\"/></svg></span>",
                HOME,
                &format!("<div class=\"step yt\" style=\"top:40px\"><i></i>Next video</div><div class=\"step yt\" style=\"top:74px;left:28px\"><i></i>And another</div><div class=\"step yt m-drop\" style=\"top:108px;left:40px;color:var(--dim)\"><i></i>Watched</div>{}", cursor("m-to-x")),
            ),
        });
        list.push(lists);
        return list;
    }
    list.push(Step {
        title: "Swipe back to the home page",
        text: "On a video, slide two fingers to the right on the trackpad. The home page comes back and the video keeps playing.",
        also: "Swipe the other way to return to the video.",
        demo: window(&yt(WAVE), &format!("{HOME}<div class=\"vid c1 m-out\"></div>"), &pad("m-right")),
    });
    list.push(Step {
        title: "Swipe forward to peek at the next one",
        text: "Slide two fingers to the left. You see a picture of the next video while this one plays on. Press space to play it instead.",
        also: "Keep swiping to go through all of them, round and round. Your Gmail accounts swipe the same way.",
        demo: window(
            &yt(WAVE),
            "<div class=\"vid c1\"></div><div class=\"vid wait c2 m-in\"><div class=\"tag m-before\" style=\"position:absolute\">Space to play</div></div><div class=\"vid c2 m-after\"></div>",
            &format!("{}<div class=\"key r m-space\">space</div>", pad("m-left")),
        ),
    });
    list.push(Step {
        title: "Hold ⌘ and swipe back to close",
        text: "The same slide to the right with ⌘ held down closes the video you're on and takes you to the home page.",
        also: "The × on the YouTube tab closes one video at a time, watched ones first. ⌘-click the × to close them all.",
        demo: window(
            &yt("<em>3</em><em class=m-less>2</em>"),
            &format!("{HOME}<div class=\"vid c1 m-gone\"></div>"),
            &format!("<div class=\"key l m-hold\">⌘</div>{}", pad("m-right")),
        ),
    });
    list.push(lists);
    list
}

pub fn page(class: &str, win: bool) -> String {
    let list = steps(win);
    let n = list.len();
    let mut css = format!("{}.tour main{{grid-template-columns:1fr repeat({n},24px) 1fr}}", include_str!("../assets/tour.css"));
    let (mut dots, mut body) = (String::new(), String::new());
    for (i, s) in list.iter().enumerate() {
        let i = i + 1;
        css += &format!("#s{i}:checked~.p{i}{{display:grid}}#s{i}{{grid-column:{}}}", i + 1);
        dots += &format!("<input type=radio name=s id=s{i} aria-label=\"Step {i} of {n}: {}\"{}>", s.title, if i == 1 { " checked" } else { "" });
        let back = if i > 1 { format!("<label class=btn for=s{}>Back</label>", i - 1) } else { String::new() };
        let next = if i < n { format!("<label class=\"btn main\" for=s{}>Next</label>", i + 1) } else { format!("<a class=\"btn main\" href=\"{}\">Start browsing</a>", crate::core::START) };
        body += &format!("<section class=p{i}><div><h1>{}</h1><p>{}</p><p class=also>{}</p><div class=go>{back}{next}</div></div>{}</section>", s.title, s.text, s.also, s.demo);
    }
    let skip = format!("<a class=skip href=\"{}\">Skip the tour</a>", crate::core::START);
    crate::core::shell("How Peak works", &format!("tour {class}"), "", &format!("<style>{css}</style><main>{dots}{skip}{body}</main>"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn tour() {
        for win in [false, true] {
            let p = super::page("", win);
            assert!(!p.contains("<script"));
            assert_eq!(p.contains("touchpad"), win);
            assert!(p.contains("Start browsing") && p.contains("Skip the tour"));
            for i in 1..=super::steps(win).len() {
                assert!(p.contains(&format!("id=s{i} ")) && p.contains(&format!("<section class=p{i}>")));
            }
            if let Ok(dir) = std::env::var("PEAK_PREVIEW") {
                for t in crate::theme::ALL {
                    crate::theme::set(t);
                    std::fs::write(format!("{dir}/tour{}-{}.html", if win { "w" } else { "" }, t.key()), super::page("", win)).unwrap();
                }
            }
        }
    }
}
