//! The question bank — the single source of truth for which question probes
//! which dimension and how much each option is worth.
//!
//! This mapping deliberately lives here rather than travelling with the user's
//! answers. A submitted answer carries only *which option was picked*; the
//! scoring rules never leave this crate, so a browser (or anyone with `curl`)
//! cannot dictate its own score.

use serde::Serialize;

/// The three axes every report is built on.
///
/// These are ordinary personality-style descriptors for self-reflection, not
/// clinical categories — see [`crate::compliance`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Dimension {
    /// 情绪 — how vividly and how quickly feelings register.
    Emotion,
    /// 社交 — whether company charges the battery or drains it.
    Social,
    /// 精力 — how much sustained output a day holds.
    Energy,
}

impl Dimension {
    /// Every dimension, in report order.
    pub const ALL: [Self; 3] = [Self::Emotion, Self::Social, Self::Energy];

    /// The Chinese label used in report headings and on the radar chart.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Emotion => "情绪",
            Self::Social => "社交",
            Self::Energy => "精力",
        }
    }

    /// A one-line gloss of what a high score on this axis means.
    #[must_use]
    pub const fn axis_hint(self) -> &'static str {
        match self {
            Self::Emotion => "分数越高，情绪信号越清晰、起伏越明显",
            Self::Social => "分数越高，越容易从人群中获得能量",
            Self::Energy => "分数越高，一天里的可用续航越长",
        }
    }
}

/// One selectable option on a question.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Choice {
    pub label: &'static str,
    /// Contribution to the dimension total, `0..=MAX_WEIGHT`.
    pub weight: u8,
}

/// The heaviest weight any single option carries. Used to normalise raw sums.
pub const MAX_WEIGHT: u8 = 3;

const fn c(label: &'static str, weight: u8) -> Choice {
    Choice { label, weight }
}

/// One question, permanently bound to the dimension it probes.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Question {
    /// 1-based, stable. Never renumber these — answers reference them.
    pub id: u8,
    pub prompt: &'static str,
    pub dimension: Dimension,
    pub options: [Choice; 4],
}

/// How many questions a complete sheet must answer.
pub const QUESTION_COUNT: usize = 20;

/// Looks up a question by its id.
#[must_use]
pub fn question(id: u8) -> Option<&'static Question> {
    QUESTIONS.iter().find(|q| q.id == id)
}

/// Number of questions probing `dimension`. Used to normalise its score.
#[must_use]
pub fn questions_in(dimension: Dimension) -> usize {
    QUESTIONS.iter().filter(|q| q.dimension == dimension).count()
}

/// The bank. Seven 情绪 questions, seven 社交, six 精力.
///
/// Option order is always ascending in the dimension: index 0 is the lowest
/// expression of the trait, index 3 the highest. Report copy relies on that.
pub static QUESTIONS: [Question; QUESTION_COUNT] = [
    // ---- 情绪 ----------------------------------------------------------
    Question {
        id: 1,
        prompt: "对方的语气突然变冷淡，你通常会——",
        dimension: Dimension::Emotion,
        options: [
            c("基本不会注意到，除非对方明说", 0),
            c("察觉到了，但很快就放下", 1),
            c("会在心里过一遍，猜猜是不是自己的问题", 2),
            c("那股变化会立刻攫住我，很难不去想", 3),
        ],
    },
    Question {
        id: 2,
        prompt: "一条发出去很久没被回复的消息，会在你脑子里停留多久？",
        dimension: Dimension::Emotion,
        options: [
            c("发完就忘了", 0),
            c("偶尔想起，不影响做别的事", 1),
            c("会时不时点开看一眼", 2),
            c("会反复读自己那条消息，琢磨哪句写得不对", 3),
        ],
    },
    Question {
        id: 3,
        prompt: "看完一部情绪很浓的电影，走出影院的你——",
        dimension: Dimension::Emotion,
        options: [
            c("已经在想晚饭吃什么了", 0),
            c("觉得不错，然后就翻篇了", 1),
            c("会安静一会儿，需要一点时间回到现实", 2),
            c("那个氛围会跟着我一两天", 3),
        ],
    },
    Question {
        id: 4,
        prompt: "别人随口一句关于你的评价，落到你这里——",
        dimension: Dimension::Emotion,
        options: [
            c("随口的话我不太往心里去", 0),
            c("看是谁说的，多数时候无所谓", 1),
            c("会被我记住，并且认真想想有没有道理", 2),
            c("很久以前的一句话我现在还能一字不差地复述", 3),
        ],
    },
    Question {
        id: 5,
        prompt: "情绪涌上来的时候，你能多快说出它叫什么名字？",
        dimension: Dimension::Emotion,
        options: [
            c("常常说不清，只知道不太舒服", 0),
            c("能分出好和不好，再细就难了", 1),
            c("大致能分辨是失望、烦躁还是委屈", 2),
            c("能相当精确地命名，甚至知道它从哪一刻开始", 3),
        ],
    },
    Question {
        id: 6,
        prompt: "如果把一天的心情画成曲线，你的那条线——",
        dimension: Dimension::Emotion,
        options: [
            c("几乎是一条直线", 0),
            c("小幅波动，起落不大", 1),
            c("有明显的几个高点和低点", 2),
            c("上上下下，一天能走完好几个来回", 3),
        ],
    },
    Question {
        id: 7,
        prompt: "独自复盘一件让你尴尬的往事时，你——",
        dimension: Dimension::Emotion,
        options: [
            c("很少会想起这种事", 0),
            c("想起来会笑一下，觉得当时挺傻", 1),
            c("会有点不自在，想赶紧换个念头", 2),
            c("身体会真实地起反应，忍不住想捂脸", 3),
        ],
    },
    // ---- 社交 ----------------------------------------------------------
    Question {
        id: 8,
        prompt: "一场十几个人的聚会结束，走出门的那一刻你——",
        dimension: Dimension::Social,
        options: [
            c("像跑完一场长跑，只想立刻回家躺平", 0),
            c("有点累，需要安静一会儿缓过来", 1),
            c("状态还行，可以顺路再逛逛", 2),
            c("整个人被点亮了，还想再续一摊", 3),
        ],
    },
    Question {
        id: 9,
        prompt: "周末窝在家里，有人临时约你出门——",
        dimension: Dimension::Social,
        options: [
            c("大概率会找个理由推掉", 0),
            c("要看是谁，多数时候更想待着", 1),
            c("会去，出门之后通常挺开心", 2),
            c("正好，我本来也待不住", 3),
        ],
    },
    Question {
        id: 10,
        prompt: "进入一个谁都不认识的新群体，你通常——",
        dimension: Dimension::Social,
        options: [
            c("待在边上，等别人先开口", 0),
            c("先观察一阵，找到合适的人再聊", 1),
            c("很快能和几个人搭上话", 2),
            c("十分钟内基本能和一圈人熟起来", 3),
        ],
    },
    Question {
        id: 11,
        prompt: "手上一件复杂的事卡住了，你的第一反应是——",
        dimension: Dimension::Social,
        options: [
            c("自己关起门来想，想通了再说", 0),
            c("先自己试试，实在不行再问", 1),
            c("找一个信得过的人聊聊，边说边理清", 2),
            c("立刻拉几个人一起讨论，人多想法才多", 3),
        ],
    },
    Question {
        id: 12,
        prompt: "连着三天没有和任何人深聊过，你会——",
        dimension: Dimension::Social,
        options: [
            c("非常享受，希望能再多几天", 0),
            c("挺自在的，没什么不妥", 1),
            c("开始有点想找人说说话", 2),
            c("明显憋得慌，会主动去找人", 3),
        ],
    },
    Question {
        id: 13,
        prompt: "排队时旁边的陌生人跟你搭话——",
        dimension: Dimension::Social,
        options: [
            c("礼貌回一句，然后低头看手机", 0),
            c("会接几句，但不太会主动展开", 1),
            c("挺自然地聊起来，不觉得别扭", 2),
            c("很喜欢这种偶遇，能一路聊到队伍尽头", 3),
        ],
    },
    Question {
        id: 14,
        prompt: "你心目中理想的一周社交安排是——",
        dimension: Dimension::Social,
        options: [
            c("零场，把时间全留给自己", 0),
            c("一场，和最熟的人", 1),
            c("两三场，有热闹也有安静", 2),
            c("越多越好，空下来反而无所适从", 3),
        ],
    },
    // ---- 精力 ----------------------------------------------------------
    Question {
        id: 15,
        prompt: "早上醒来的第一个小时，你的状态——",
        dimension: Dimension::Energy,
        options: [
            c("需要很久才能真正清醒", 0),
            c("得靠一杯咖啡把自己启动", 1),
            c("醒来不久就能进入状态", 2),
            c("睁眼就是满格，是我一天里最好的时段", 3),
        ],
    },
    Question {
        id: 16,
        prompt: "一天当中，你能真正进入专注状态的时间大约有——",
        dimension: Dimension::Energy,
        options: [
            c("不到一小时，而且很容易被打断", 0),
            c("一两个小时，得挑对时候", 1),
            c("三四个小时，比较稳定", 2),
            c("五小时以上，需要的时候还能再往上顶", 3),
        ],
    },
    Question {
        id: 17,
        prompt: "刚做完一件很耗神的事，接下来——",
        dimension: Dimension::Energy,
        options: [
            c("这一天基本报废了", 0),
            c("需要休息大半天才能回血", 1),
            c("歇一会儿就能接着做点别的", 2),
            c("几乎不用缓，可以直接进下一件", 3),
        ],
    },
    Question {
        id: 18,
        prompt: "面对一件需要连续推进两周的任务，你——",
        dimension: Dimension::Energy,
        options: [
            c("开头很猛，两三天后就掉线了", 0),
            c("需要不断给自己找动力才推得动", 1),
            c("能保持一个不快但不断的节奏", 2),
            c("越做越顺，中途基本不掉速", 3),
        ],
    },
    Question {
        id: 19,
        prompt: "下午三四点，你通常——",
        dimension: Dimension::Energy,
        options: [
            c("整个人是空的，什么也做不进去", 0),
            c("明显犯困，效率打对折", 1),
            c("略有下滑，稍微调整就好", 2),
            c("和上午没什么差别", 3),
        ],
    },
    Question {
        id: 20,
        prompt: "一周里，你最多能承受几件「需要打起精神」的事？",
        dimension: Dimension::Energy,
        options: [
            c("一件就已经很满了", 0),
            c("两件，再多就顾不过来", 1),
            c("三四件，安排得开", 2),
            c("五件以上，我习惯把日程排满", 3),
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_contiguous() {
        for (i, q) in QUESTIONS.iter().enumerate() {
            assert_eq!(usize::from(q.id), i + 1, "question ids must be 1..=20 in order");
        }
    }

    #[test]
    fn every_dimension_is_probed() {
        for d in Dimension::ALL {
            assert!(questions_in(d) >= 6, "{d:?} needs enough questions to be meaningful");
        }
        let total: usize = Dimension::ALL.iter().map(|d| questions_in(*d)).sum();
        assert_eq!(total, QUESTION_COUNT);
    }

    #[test]
    fn options_ascend_from_zero_to_max() {
        for q in &QUESTIONS {
            let weights: Vec<u8> = q.options.iter().map(|o| o.weight).collect();
            assert_eq!(weights, vec![0, 1, 2, MAX_WEIGHT], "question {} is mis-weighted", q.id);
            for o in &q.options {
                assert!(!o.label.is_empty(), "question {} has an empty option", q.id);
            }
        }
    }

    #[test]
    fn lookup_finds_every_question_and_rejects_the_rest() {
        for q in &QUESTIONS {
            assert!(question(q.id).is_some());
        }
        assert!(question(0).is_none());
        assert!(question(21).is_none());
    }
}
