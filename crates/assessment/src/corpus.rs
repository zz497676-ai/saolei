//! The narrative corpus.
//!
//! Every sentence a reader ever sees is written here, by hand, in advance. The
//! engine's job is to *select and assemble* — never to generate. That is the
//! whole reason a 2500-character report can be delivered in single-digit
//! milliseconds, be byte-for-byte reproducible, and be asserted on by tests.
//!
//! Indexing is deliberately coarse:
//!
//! - per-axis copy is keyed by `(Dimension, Band)` — nine slots;
//! - interaction copy is keyed by `(pair, Relation)` — nine more.
//!
//! Keying interactions on the *gap* rather than on the absolute levels is what
//! keeps this file writable: "情绪明显高于精力" is one meaningful pattern,
//! whereas enumerating all 27 level triples would be 27 near-duplicates.
//!
//! Everything here is reviewed against [`crate::compliance::BANNED_TERMS`] by
//! `tests/constitution.rs`.

use crate::question::Dimension;
use crate::score::{Band, Relation};

/// The pair of axes an interaction paragraph is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pair {
    /// 情绪 vs 精力 — the most consequential gap of the three.
    EmotionEnergy,
    /// 社交 vs 精力 — where burnout usually starts.
    SocialEnergy,
    /// 情绪 vs 社交 — how much of what you feel reaches other people.
    EmotionSocial,
}

impl Pair {
    /// Every pair, in report order.
    pub const ALL: [Self; 3] = [Self::EmotionEnergy, Self::SocialEnergy, Self::EmotionSocial];

    /// The two dimensions, in the order the [`Relation`] is computed.
    #[must_use]
    pub const fn axes(self) -> (Dimension, Dimension) {
        match self {
            Self::EmotionEnergy => (Dimension::Emotion, Dimension::Energy),
            Self::SocialEnergy => (Dimension::Social, Dimension::Energy),
            Self::EmotionSocial => (Dimension::Emotion, Dimension::Social),
        }
    }
}

/// The framing paragraph that opens every report.
pub const PREAMBLE: &str = "先说清楚这份报告是什么：它不是一次评判，也不是给你贴一个标签然后让你带着它过一辈子。\
它只是把你刚才那二十个选择，换算成三条可以互相比较的曲线，然后告诉你这三条曲线放在一起通常意味着什么。\
你完全可以不同意其中的任何一句——事实上，你读到哪里觉得「这说的不是我」，那个地方往往比说中的部分更值得停下来想一想。\
下面的内容按情绪、社交、精力三个维度展开，最后给出一份可以从今天下午就开始执行的行动清单。";

/// The framing paragraph that opens the caution section.
pub const CAUTION_PREAMBLE: &str =
    "任何一种特质都同时是资源和代价，区别只在于你有没有意识到自己正在付哪一笔。\
这一节讲的不是你的缺点，而是你这个组合最容易踩进去的三个坑——它们通常不是因为你做错了什么，\
而是因为你把某个原本管用的策略，用在了它不管用的场合。";

/// The heading and opening clause for one axis at one band.
///
/// Roughly 120 characters — the short version that appears in the profile
/// summary before the deep dive.
#[must_use]
pub const fn opening(dimension: Dimension, band: Band) -> &'static str {
    use Band::{High, Low, Moderate};
    match (dimension, band) {
        (Dimension::Emotion, Low) => "你的情绪信号是低音量的。世界发生了什么，你多半知道，但那件事很少能在你身上激起持久的回响。\
别人形容为「翻江倒海」的时刻，落到你这里往往只是一阵轻微的涟漪，然后就过去了。",
        (Dimension::Emotion, Moderate) => "你的情绪有清晰的轮廓，但不至于失控。该高兴的时候你高兴，该难过的时候你难过，\
而且大多数时候你能在合理的时间里从一种状态走到另一种状态。这是一种被低估的能力。",
        (Dimension::Emotion, High) => "你的情绪分辨率很高。一个语气的变化、一个停顿的长度、一句话里多出来的那个「吧」字，\
在你这里都是有信息量的。你不是想太多，你是真的接收到了更多。",
        (Dimension::Social, Low) => "人群会消耗你，而独处会补充你。这不是害羞，也不是不擅长——\
你可能社交技巧相当好，只是每一次使用它都在扣电量，而且扣得比别人快。",
        (Dimension::Social, Moderate) => "你在人群和独处之间没有明显的偏好，两边都能待，两边都不上瘾。\
你会根据对象和场合调整投入程度，而不是被某种固定倾向推着走。",
        (Dimension::Social, High) => "人是你的能量来源。一场好的对话之后，你不是变累了，而是变精神了。\
长时间独处对你来说不是休息，更像是断电。",
        (Dimension::Energy, Low) => "你一天里可用的电量是有限的，而且这个限制是真实的，不是意志力的问题。\
你比大多数人更早地感受到「做不动了」这个信号，也更需要认真对待它。",
        (Dimension::Energy, Moderate) => "你的续航是够用的：能撑住一天的正常安排，也能应付偶尔的加码，\
但连续高强度之后需要真正的恢复，而不是一杯咖啡。",
        (Dimension::Energy, High) => "你的电池容量比大多数人大。同样的一天，你能在里面塞进更多的事，\
而且到晚上还剩着余量。这让你在长期项目上有天然的优势。",
    }
}

/// The long-form analysis for one axis at one band — the body of the report.
///
/// Roughly 420 characters each. Three of these appear in every report.
#[must_use]
pub const fn deep_dive(dimension: Dimension, band: Band) -> &'static str {
    use Band::{High, Low, Moderate};
    match (dimension, band) {
        (Dimension::Emotion, Low) => "低起伏最直接的好处，是你能在别人乱掉的时候保持判断力。冲突现场、坏消息、突发状况——\
这些场合里最需要的就是一个不会被情绪带走的人，而你天然就是那个人。别人需要花很大力气才能做到的「先冷静下来」，\
对你来说几乎是默认状态。这在需要长期决策、需要面对拒绝、需要反复承受不确定性的事情上，是一项非常硬的优势。\n\n\
但同一枚硬币的另一面是：情绪也是一种信息，而你的接收灵敏度较低，意味着有些信号会被你漏掉。\
你可能在一段已经出问题的关系里待很久，才后知后觉地发现不对；也可能在自己已经透支的时候，\
因为「没觉得多难受」而继续硬撑下去。更常见的情况是别人向你表达情绪时，你给出的是解决方案，\
而对方要的其实只是被听见——你不是不在乎，你只是没有接到那个频段的信号。\
对你来说，学会用提问代替判断，往往比学会共情更实际、也更容易做到。",
        (Dimension::Emotion, Moderate) => "中等的情绪幅度意味着你既不会被感受淹没，也不会与它失联。\
你能感觉到事情不对劲，也能在感觉到之后继续把手上的事做完——这两件事能同时成立，比听上去要难得多。\
在团队里，这类人通常承担着一个很少被命名的角色：翻译。你能听懂高敏感的人在说什么，\
也能把它转述成低敏感的人听得进去的话，于是很多本来会升级的摩擦在你这里就消化掉了。\n\n\
需要留意的是，「还行」是一种很容易被忽略的状态。因为你的情绪很少极端，\
所以你的不舒服往往不够响亮，不足以让你自己或者别人认真对待。\
真正的疲惫和积累的委屈会以一种很平缓的方式堆积，直到某天你突然对一件很小的事失去耐心。\
建议是给自己设一个固定的检查点——不必等到难受，只是定期问一句「最近有什么事我一直没处理」，\
因为你的预警系统不会主动拉响警报，它需要你手动去读。",
        (Dimension::Emotion, High) => "高分辨率的感受力是一种真实的能力，而不是需要被修好的毛病。\
你能在一屋子人里迅速判断出气氛的走向，能在别人开口之前就知道他要说什么，\
能记住三年前某个下午的光线和当时的心情。这种能力让你在需要理解人的领域——写作、设计、咨询、教学、任何要打动别人的工作——\
拥有别人补不上的先发优势。很多你以为是「大家都能感觉到」的东西，其实只有你感觉到了。\n\n\
代价是你的处理负载常年偏高。同样在一个会议室里坐两小时，你处理的信息量可能是旁边那位同事的三倍，\
所以你更累是完全合理的，不需要为此责怪自己不够坚强。更麻烦的是反刍：一件已经结束的事，\
在你脑子里还会继续播放很多遍，每一遍都消耗真实的精力。\
一个具体有效的做法是给回想设定容器——把它限制在固定的时间和固定的形式里，\
比如每天睡前十五分钟写下来。写下来的东西之所以能停下来，是因为它终于有了一个不在你脑子里的存放位置。",
        (Dimension::Social, Low) => "偏好独处的人在这个鼓励曝光的时代常常被误读成缺乏自信，但这两件事没有关系。\
你的优势非常具体：你能长时间待在一件事里而不需要外部反馈来维持动力，\
你的判断不容易被房间里最大声的人带偏，你和少数几个人建立的关系往往比别人的一大圈关系都更深。\
需要深度而非广度的工作——研究、创作、分析、任何要求把一个问题想到底的事——本来就更适合你这样的人。\n\n\
风险主要有两个。一是能见度：你不主动出现，别人就真的会想不起你，\
很多机会不是因为你不够好而错过，只是因为在那个决定的房间里没人提到你的名字。\
二是求助的门槛：你习惯自己扛，于是问题往往要长到相当大了才会被别人知道，而那时候能帮上忙的余地已经小了很多。\
这两个问题的解法都不是「变得外向」，而是把社交当成一件需要预算的事去安排：\
每月固定联系三到五个关键的人，每次十五分钟，日程上写死。低频但可靠，这才是符合你能量结构的方案。",
        (Dimension::Social, Moderate) => "居中的社交倾向给了你一种切换的自由：你可以在需要合作的时候投入进去，\
也可以在需要专注的时候退出来，而且两次切换之间不需要付出多少额外的代价。\
大多数团队最缺的其实就是这种人——外向的人容易把会开成聊天，内向的人容易在需要沟通的时候消失，\
而你两边都能兼顾，所以你常常在不知不觉中成了信息真正流通的那个节点。\n\n\
但灵活也意味着缺少一个明确的默认值。你可能会发现自己的社交安排完全是被别人的邀约决定的：\
有人约就出去，没人约就在家，看起来两边都行，实际上从来没有主动选过。\
时间久了会出现一种说不清的空——不是孤独，也不是过载，而是没有一段关系是你亲手经营出来的。\
建议是主动选定少数几段关系，把它们从「随缘」升级为「维护」：定期、具体、由你发起。\
你的切换能力是资产，但资产需要被投向某个地方才会产生回报。",
        (Dimension::Social, High) => "从人身上获得能量的人有一项别人学不来的本事：你能把一群互不相识的人变成一个真正的团体。\
你记得住细节，接得住冷场，能在气氛要僵的时候自然地把话头递给下一个人。\
在几乎所有需要协作、销售、动员、连接的场合，你的效率都会明显高于平均水平，\
而且你做这些事的时候是舒服的，不是在硬撑——这一点让你可以持续很久而不觉得勉强。\n\n\
两个需要提防的地方。第一是独处能力会因为长期不用而退化，\
于是当你不得不一个人待着的时候——出差、生病、朋友都忙——你会比别人更难受，甚至会为了避开独处而去参加根本不想去的局。\
第二是热闹容易替代深度：一周见了二十个人，可能一次真正的对话都没发生。\
你不缺连接的数量，你可能缺连接的浓度。一个很小的调整是每周留出一段固定的独处时间，\
不是作为惩罚，而是作为训练——你需要确认自己在没有观众的时候依然是完整的。",
        (Dimension::Energy, Low) => "低续航最需要的不是鼓励，而是承认。你的电量确实比别人少，\
这既不是懒，也不是态度问题，而是一个需要被纳入计划的客观条件。\
承认它之后，很多事情反而会变好：你会停止用「明天一定能补回来」来欺骗自己，\
开始按真实的容量来安排事情，而按真实容量安排的计划，完成率往往比雄心勃勃的计划高得多。\n\n\
具体的策略有三条，都很朴素但确实管用。第一，一天只安排一件重要的事，\
其余的都是加分项——这样你的每一天都是成功的，而不是每一天都欠着债。\
第二，把最重要的事放在你电量最高的那个时段，并且保护它，不要让会议和消息吃掉它。\
第三，把恢复当成日程的一部分写进去，而不是等到崩溃了才被动休息；\
主动的休息成本很低，被动的休息成本极高。你的问题从来不是产出不够，而是分配失当——\
同样的电量，用对地方能做成的事，比撒出去多得多。",
        (Dimension::Energy, Moderate) => "中等续航是最容易被自己误判的一档。你既有能力承接额外的任务，\
又不至于像高续航的人那样毫无察觉地一路加码，所以你通常处在一个「还能再来一点」的状态里。\
问题在于这个「还能再来一点」是没有尽头的：每一次单独看都合理，累积起来就变成了长期的轻度透支，\
而轻度透支的坏处是它永远不够严重到让你停下来。\n\n\
你需要的不是更强的意志力，而是一个外部的刹车。可以是硬性的时间边界，\
比如晚上八点之后不再处理工作；也可以是数量上限，比如同一周最多接三件需要打起精神的事，满了就明确地推掉第四件。\
关键在于这个规则要在你还感觉良好的时候生效，因为等你感觉不好了，判断力已经先一步下降了。\
另外值得建立的是恢复效率的意识：找出对你真正有效的那种休息——\
有人靠睡，有人靠运动，有人靠一个人走很久的路——然后把它固定下来。\
你的容量是够的，你缺的只是一个不让它被无声侵蚀的机制。",
        (Dimension::Energy, High) => "高续航是一项非常昂贵的天赋：同样的二十四小时，你能装进去的内容比别人多，\
而且在别人已经掉速的第十天，你还在原来的节奏上。这在任何需要长期投入的事情上都会形成复利，\
因为绝大多数竞争不是比谁起跑快，而是比谁还在跑。你大概已经习惯了这一点，\
甚至意识不到它是一种优势，只是隐约觉得别人为什么那么容易累。\n\n\
恰恰是这种「意识不到」构成了主要风险。第一，你会低估别人的消耗，\
用自己的标准去要求同事、伴侣或者朋友，于是显得苛刻，而你自己完全不觉得。\
第二，你的疲劳信号出现得晚，一旦出现往往已经积累了很久，所以你更需要按时间而不是按感觉来休息——\
不是「累了就休息」，而是「到点就休息」，哪怕当时并不累。\
第三，容量大最容易招来的不是好机会，而是所有人推过来的杂事。\
你真正需要练的不是承受力，而是拒绝的能力：你的续航应该用来做深的事，而不是用来做多的事。",
    }
}

/// The interaction paragraph for one pair of axes at a given relation.
///
/// Roughly 200 characters each. Three appear in every report.
#[must_use]
pub const fn interaction(pair: Pair, relation: Relation) -> &'static str {
    use Relation::{Balanced, Leads, Trails};
    match (pair, relation) {
        (Pair::EmotionEnergy, Leads) => "**情绪明显高于精力。** 这是三种组合里最耗人的一种，\
也是最值得你认真对待的一条信息：你的感受力提供了大量需要处理的输入，而你的电量不足以把它们都处理完。\
结果就是未完成的情绪不断堆积，形成一种「什么都没做却已经很累」的感觉。\
对你来说，减少输入通常比提高效率更有效——更少的社交媒体、更少的群聊、更少同时进行的关系，\
不是为了逃避，而是为了让你有余力真正消化那些重要的。",
        (Pair::EmotionEnergy, Balanced) => "**情绪与精力大致匹配。** 你感受到的量和你能处理的量是相称的，\
这意味着你很少会陷入那种被自己的感受压垮的状态。这是一个相当健康的结构，值得保护。\
需要注意的是它对节奏变化比较敏感：当外部压力突然增加，两条曲线会一起往下走，\
而不是像失衡的人那样只塌一边。所以对你来说，早期预警比事后补救重要得多——\
一旦发现两边同时变差，那通常说明问题出在环境上，而不是出在你身上。",
        (Pair::EmotionEnergy, Trails) => "**精力明显高于情绪。** 你有充足的执行力，却不太容易被内在的感受推动，\
这让你在需要持续产出的场合非常可靠。风险在于方向感：因为「不太难受」，\
你可能会在一件其实并不适合你的事情上坚持很久，直到某天忽然觉得毫无意义。\
你的续航会掩盖问题存在的时间。建议给自己安排定期的方向复盘——\
不是问「我能不能坚持」，你当然能，而是问「这件事我还想要吗」。",
        (Pair::SocialEnergy, Leads) => "**社交需求高于精力供给。** 你想见的人比你的身体能支撑的多，\
于是常常出现这样的循环：兴致勃勃地答应，到了当天勉强赴约，回家后需要很久才能缓过来，\
然后在下一个邀约到来时又重复一遍。这不是自制力的问题，是预算的问题。\
真正有用的做法是把社交从「随时可约」改成「有限席位」：\
每周给出固定的两到三个名额，用完为止。稀缺会自动帮你筛掉那些其实并不重要的场合。",
        (Pair::SocialEnergy, Balanced) => "**社交需求与精力供给相称。** 你想见人的频率和你能承受的频率基本一致，\
所以你很少经历那种「答应了又后悔」的拉扯。这让你的社交关系比大多数人稳定，\
因为你不需要靠临时取消来保护自己。可以留意的是，这种平衡建立在当前的生活节奏上；\
一旦工作强度或者作息发生较大变化，两边不会同步调整，通常是精力先降而习惯还在。\
换节奏的时候，主动重新校准一次社交频率，比等身体来提醒你要便宜得多。",
        (Pair::SocialEnergy, Trails) => "**精力高于社交需求。** 你有富余的产能，但不太需要从人群里获取动力，\
这是一个很适合做长线独立工作的结构：你可以一个人推进很久而不觉得孤单，也不容易因为缺少反馈就停下来。\
唯一要留心的是可见度和信息面。你不缺执行力，你可能缺的是知道该往哪里执行——\
而这类信息往往只在对话里流通，不在文档里。建议把「定期和人聊」当成一项工作任务来安排，\
不为社交，只为获取那些不会主动送到你面前的信息。",
        (Pair::EmotionSocial, Leads) => "**感受强度高于社交倾向。** 你感觉到很多，但表达出来的比例不高，\
很多东西是在你心里独自完成消化的。好处是你不太会把情绪倾倒给别人，别人和你相处很轻松；\
代价是别人几乎不知道你正在经历什么，于是在你真正需要支持的时候，\
身边的人往往完全没有察觉——他们不是冷漠，他们是真的不知道。\
你不需要变得爱倾诉，只需要在少数几个人面前把阈值降低一点点，说出来的那一句往往就够了。",
        (Pair::EmotionSocial, Balanced) => "**感受强度与社交倾向相称。** 你感觉到的和你愿意说出来的大致成比例，\
这让你的人际关系比较少出现误解——别人对你的印象和你的真实状态之间没有太大落差。\
这种一致性本身就是一种稀缺品，很多关系里的疲惫恰恰来自维持一个和内心不一致的外壳。\
需要注意的只有一点：一致不等于全说，你依然有权保留。\
把「不说」当成一种主动的选择，而不是等到被问起才决定，会让这份一致更可持续。",
        (Pair::EmotionSocial, Trails) => "**社交倾向高于感受强度。** 你乐于和人相处，但不太容易被情绪牵动，\
这个组合让你成为很多人眼里最好相处的那类人：你在场、你参与、你不制造压力。\
你也因此常常被推到调解者的位置上，因为你能在别人激动的时候保持平稳。\
要留意的是这个角色的隐形成本：别人会默认你没有需要被照顾的时刻，\
连你自己可能也这么认为。偶尔说一句「这件事我其实不太舒服」，不会破坏你的形象，\
反而会让那些关系变得真实一些。",
    }
}

/// The pitfall paragraph for one axis at one band.
///
/// Roughly 140 characters each. Three appear in every report.
#[must_use]
pub const fn caution(dimension: Dimension, band: Band) -> &'static str {
    use Band::{High, Low, Moderate};
    match (dimension, band) {
        (Dimension::Emotion, Low) => {
            "**把「我没事」当成事实。** 你的不舒服信号本来就弱，\
所以当你说没事的时候，你多半是真心的——但这不等于真的没事。\
对你来说，判断状态更可靠的依据是行为而不是感觉：睡眠变了吗？拖延变多了吗？对小事的耐心变短了吗？\
这些外部指标比你的主观感受更早发现问题。"
        }
        (Dimension::Emotion, Moderate) => {
            "**默认自己「还撑得住」。** 中等幅度的坏处是它永远不够响，\
所以你的问题总是排在别人的问题后面。你会先处理那个明显崩溃的同事，\
再处理那个明显难过的朋友，然后发现自己的事一直没轮到。\
建议是把自己也放进那个队列里，而不是永远排在末尾。"
        }
        (Dimension::Emotion, High) => {
            "**把敏感当成需要修正的缺陷。** 你可能听过太多次「你想太多了」，\
以至于开始怀疑自己的感知本身。但你接收到的信息多数时候是真实存在的，\
真正需要调整的不是接收，而是处理：给情绪一个出口和一个截止时间，\
而不是试图让自己不再感觉到它。压制的成本远高于疏导。"
        }
        (Dimension::Social, Low) => {
            "**把独处的偏好扩大成对所有人的回避。** 保护电量是合理的，\
但节能久了会变成惯性，最后连那几段真正重要的关系也一起省掉了。\
区分「这场我不想去」和「所有场我都不去」很重要——前者是策略，后者是滑坡。"
        }
        (Dimension::Social, Moderate) => {
            "**让别人的邀约替你做决定。** 你两边都能待，\
于是很容易从来不主动选。结果是你的社交生活完全由外部节奏决定，\
热闹的时候被填满，安静的时候空着，而你始终没有一段是自己经营的。"
        }
        (Dimension::Social, High) => {
            "**用密度掩盖深度。** 见的人多不等于被理解得多，\
而你恰恰最容易在人群里感到一种说不出的孤单。\
另外要提防的是你会习惯性地照顾全场气氛，把自己那份需要压到最后——\
因为你太擅长做那个让别人舒服的人了。"
        }
        (Dimension::Energy, Low) => {
            "**用意志力去补容量。** 这是最常见也最昂贵的错误。\
容量是结构性的，意志力只能透支它，不能扩大它。\
每一次硬撑都在向明天借电，而利息通常在你最需要状态的那天到期。"
        }
        (Dimension::Energy, Moderate) => {
            "**在感觉还行的时候不断加码。** 你的每一次「再来一点」单看都成立，\
但它们会累积成一条缓慢下滑的曲线，而这条曲线不会给你明确的警报。\
边界要在状态好的时候设定，因为状态差的时候你已经没有判断力去设了。"
        }
        (Dimension::Energy, High) => {
            "**把容量全部用在数量上。** 你能接住所有推过来的事，\
于是所有事都会被推到你这里，最后你会发现自己非常忙碌但没有做成任何一件深的事。\
另外，请不要用自己的续航去衡量别人的努力程度——那不是同一把尺子。"
        }
    }
}

/// Two concrete actions for one axis at one band. Six appear in every report.
///
/// Each entry is `(title, detail, horizon_label)`.
#[must_use]
pub const fn actions(
    dimension: Dimension,
    band: Band,
) -> [(&'static str, &'static str, &'static str); 2] {
    use Band::{High, Low, Moderate};
    match (dimension, band) {
        (Dimension::Emotion, Low) => [
            ("建立行为型自检", "别依赖感觉判断状态。每周固定看三个客观指标：睡眠时长、拖延次数、对小事的耐心。任意两项变差就当作预警，不管你主观上觉得多好。", "本周"),
            ("把解决方案往后放三十秒", "别人向你讲述情绪时，先复述一遍你听到的内容，再问「你是想聊聊还是想解决」。这一句能避免绝大多数「你根本不懂我」的争执。", "今天"),
        ],
        (Dimension::Emotion, Moderate) => [
            ("给自己排一个固定的检查点", "每周挑一个固定时间，写下「这周有什么事我一直没处理」。你的预警系统不会自己响，需要你手动去读。", "本周"),
            ("把自己放进优先队列", "下一次你同时面对别人的急事和自己的要紧事时，至少有一次选自己。不是自私，是校准——你的默认排序已经偏得太久了。", "本月"),
        ],
        (Dimension::Emotion, High) => [
            ("给回想设一个容器", "睡前十五分钟，把当天反复出现的那件事写下来，写完就合上。写下来之所以能停，是因为它终于有了一个不在你脑子里的存放位置。", "今天"),
            ("主动降低输入带宽", "关掉三个群的提醒，取关五个让你不舒服的账号。你的处理负载本来就高，减少输入比提高效率有效得多。", "本周"),
        ],
        (Dimension::Social, Low) => [
            ("把关键关系写进日程", "选三到五个真正重要的人，每月各聊十五分钟，在日历上写死。低频但可靠，这才符合你的能量结构。", "本月"),
            ("提前一步求助", "下次遇到卡住的事，在你觉得「还能自己搞定」的时候就开口。你的求助阈值太高，等你开口时往往已经晚了。", "本周"),
        ],
        (Dimension::Social, Moderate) => [
            ("主动挑三段关系来经营", "从随缘升级为维护：由你发起、定期、具体。你的切换能力是资产，但资产需要被投向某处才有回报。", "本月"),
            ("每周主动发起一次", "不等邀约，自己约一次。哪怕只是一顿午饭。目的是把默认值从被动改成主动。", "本周"),
        ],
        (Dimension::Social, High) => [
            ("每周留一段独处时间", "固定两小时，不社交、不刷手机。不是惩罚，是训练——确认自己在没有观众的时候依然是完整的。", "本周"),
            ("把一次热闹换成一次深聊", "同样的时间，选一个人聊到第三层。你不缺连接的数量，你缺的是浓度。", "本月"),
        ],
        (Dimension::Energy, Low) => [
            ("一天只安排一件要紧事", "其余都算加分项。这样你的每一天都是完成的，而不是每一天都在欠债。", "今天"),
            ("保护你的高电量时段", "找出一天里状态最好的那两小时，把它留给最重要的事，并挡掉会议和消息。同样的电量，用对地方差别极大。", "本周"),
        ],
        (Dimension::Energy, Moderate) => [
            ("设一条硬性边界", "比如晚上八点后不处理工作，或者一周最多接三件费神的事。规则要在你状态好的时候生效才有意义。", "本周"),
            ("找出你真正有效的恢复方式", "睡觉、运动、独自走路——测试两周，找到那个真正能让你回血的，然后把它固定进日程。", "本月"),
        ],
        (Dimension::Energy, High) => [
            ("按时间休息，不按感觉", "你的疲劳信号出现得晚。设定固定的休息点并遵守它，哪怕当时完全不累。", "今天"),
            ("练习拒绝", "本周至少推掉一件你完全接得住但并不重要的事。你的续航应该用来做深的事，不是用来做多的事。", "本周"),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chars(s: &str) -> usize {
        s.chars().filter(|c| !c.is_whitespace()).count()
    }

    // Floors set just under the shortest fragment currently written. These are
    // regression guards against a slot being emptied or stubbed out; the real
    // length requirement is asserted end-to-end in `tests/constitution.rs`,
    // which is what would catch a slow erosion of the whole corpus.
    #[test]
    fn every_axis_slot_is_filled_and_long_enough() {
        for d in Dimension::ALL {
            for b in Band::ALL {
                assert!(chars(opening(d, b)) >= 50, "{d:?}/{b:?} opening is too short");
                assert!(chars(deep_dive(d, b)) >= 320, "{d:?}/{b:?} deep dive is too short");
                assert!(chars(caution(d, b)) >= 75, "{d:?}/{b:?} caution is too short");
            }
        }
    }

    #[test]
    fn every_interaction_slot_is_filled() {
        for p in Pair::ALL {
            for r in [Relation::Leads, Relation::Balanced, Relation::Trails] {
                assert!(chars(interaction(p, r)) >= 150, "{p:?}/{r:?} interaction is too short");
            }
        }
    }

    #[test]
    fn every_action_slot_has_two_concrete_items() {
        for d in Dimension::ALL {
            for b in Band::ALL {
                for (title, detail, horizon) in actions(d, b) {
                    assert!(!title.is_empty(), "{d:?}/{b:?} action needs a title");
                    assert!(chars(detail) >= 30, "{d:?}/{b:?} action detail is too thin");
                    assert!(
                        matches!(horizon, "今天" | "本周" | "本月"),
                        "{d:?}/{b:?} has an unrecognised horizon {horizon}"
                    );
                }
            }
        }
    }

    #[test]
    fn pairs_reference_distinct_axes() {
        for p in Pair::ALL {
            let (a, b) = p.axes();
            assert_ne!(a, b);
        }
    }
}
