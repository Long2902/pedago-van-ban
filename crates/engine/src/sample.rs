//! Built-in sample documents and templates (original text, generated in code).

use wordcraft_doc::para::InlineObject;
use wordcraft_doc::props::{Align, Border, BorderStyle, Borders, CharProps, NumRef, Rgb, TabAlign, TabLeader, TabStop, TextColor};
use wordcraft_doc::{Block, Document, ListKind, Paragraph, PartKind, Table, para_block};

fn para(text: &str) -> Paragraph {
    Paragraph::with_text(text, CharProps::default())
}

fn styled(text: &str, style: &str) -> Paragraph {
    para(text).styled(style)
}

/// Append text with formatting to a paragraph.
fn add(p: &mut Paragraph, text: &str, props: CharProps) {
    let at = p.len();
    let _ = p.insert_text(at, text, &props);
}

fn bold() -> CharProps {
    CharProps { bold: Some(true), ..Default::default() }
}
fn italic() -> CharProps {
    CharProps { italic: Some(true), ..Default::default() }
}

/// The showcase document: a short studio handbook with headings, lists, a table, a quote,
/// a footer with page numbers.
pub fn sample_document() -> Document {
    let mut d = Document::new();
    d.core.title = "The Open Studio Handbook".into();
    d.core.creator = "WordCraft".into();
    let mut b: Vec<Block> = Vec::new();
    b.push(Block::Para(styled("The Open Studio Handbook", "Title")));
    b.push(Block::Para(styled("How a small community of makers shares space, tools and time", "Subtitle")));
    let mut intro = para("Every Thursday evening the old print shop on Alder Street fills with people who make things. ");
    add(&mut intro, "Painters", bold());
    add(&mut intro, " set up by the north windows, ", CharProps::default());
    add(&mut intro, "letterpress", italic());
    add(
        &mut intro,
        " regulars claim the back room, and somebody always brings bread. This handbook collects what we have learned about running a shared studio: the routines that keep it pleasant, the tools we pool, and the small agreements that let thirty strangers become a crew.",
        CharProps::default(),
    );
    b.push(Block::Para(intro));
    b.push(Block::Para(styled("Why share a studio?", "Heading1")));
    b.push(Block::Para(para("Rent is the obvious reason, but it is not the best one. A shared room puts your work next to work you would never have seen otherwise. A ceramicist explains glaze chemistry to a comic artist; a photographer borrows a weaver's loom for a still life. The cross-talk is the point.")));
    let mut quote = styled("A studio is a place where unfinished things are welcome.", "Quote");
    quote.props.space_before = Some(12.0);
    b.push(Block::Para(quote));
    b.push(Block::Para(styled("What we agree on", "Heading2")));
    let mut num = d.numbering.clone();
    let bullets = num.add_list(ListKind::Bullet);
    let steps = num.add_list(ListKind::Numbered);
    d.numbering = num;
    for (lead, rest) in [
        ("Clean as you go. ", "Leave a table the way you would like to find it."),
        ("Label what is yours. ", "Unlabelled supplies on the commons shelf are fair game."),
        ("Ask before you borrow. ", "Even from the shelf, a quick note helps everyone keep track."),
        ("Quiet hours ", "run from 9 to 11 on weekday mornings."),
    ] {
        let mut p = Paragraph::new().styled("ListParagraph");
        add(&mut p, lead, bold());
        add(&mut p, rest, CharProps::default());
        p.props.numbering = Some(NumRef { num: bullets, level: 0 });
        b.push(Block::Para(p));
    }
    b.push(Block::Para(styled("Shared equipment", "Heading2")));
    b.push(Block::Para(para("The table below lists what the membership owns together and who keeps each item in working order.")));
    let rows = [
        ["Equipment", "Location", "Steward", "Booking"],
        ["Etching press", "Back room", "Mara O.", "Sign-up sheet"],
        ["Kiln (cone 10)", "Yard shed", "Theo P.", "48 h notice"],
        ["Large-format printer", "Office", "Ines R.", "Calendar"],
        ["Light table", "North windows", "Anyone", "First come"],
    ];
    let mut t = Table::new(rows.len(), 4, 468.0);
    t.props.style = Some("GridTable4AccentBlue".into());
    for (r, row) in rows.iter().enumerate() {
        for (c, txt) in row.iter().enumerate() {
            if let Some(cell) = t.rows.get_mut(r).and_then(|x| x.cells.get_mut(c)) {
                cell.blocks = vec![para_block(para(txt))];
            }
        }
    }
    if let Some(r) = t.rows.first_mut() {
        r.props.header = true;
    }
    b.push(Block::Table(t));
    b.push(Block::Para(styled("Opening the studio", "Heading2")));
    for s in [
        "Switch on the main breaker by the door.",
        "Open both skylights unless it is raining.",
        "Start the kettle. This step is not optional.",
        "Check the booking sheet for the kiln and press.",
    ] {
        let mut p = para(s).styled("ListParagraph");
        p.props.numbering = Some(NumRef { num: steps, level: 0 });
        b.push(Block::Para(p));
    }
    b.push(Block::Para(styled("Membership", "Heading1")));
    let mut m = para("Membership is ");
    add(&mut m, "pay what you can", CharProps { bold: Some(true), color: Some(TextColor::Rgb(Rgb(0x15, 0x60, 0x82))), ..Default::default() });
    add(
        &mut m,
        ", reviewed every season. New members shadow a regular for their first two visits, and everyone takes one cleaning shift a month. If you have never made anything before, you are exactly who we hoped would show up.",
        CharProps::default(),
    );
    b.push(Block::Para(m));
    let mut h = para("Questions go to the front desk, or to the notice board by the sink. ");
    add(
        &mut h,
        "Visit the community board",
        CharProps { style: Some("Hyperlink".into()), link: Some("https://getartcraft.com/".into()), ..Default::default() },
    );
    add(&mut h, " for events.", CharProps::default());
    b.push(Block::Para(h));
    d.body = b.into_iter().map(std::sync::Arc::new).collect();
    // Footer: centred page number.
    let mut f = Paragraph::new().styled("Footer");
    f.props.align = Some(Align::Center);
    let _ = f.insert_object(
        0,
        InlineObject::Field { instr: "PAGE".into(), result: "1".into(), locked: false, dirty: false, code: false, form: String::new() },
        &CharProps::default(),
    );
    let fid = d.add_part(PartKind::Footer, vec![para_block(f)]);
    d.last_section.footers.default = Some(fid);
    let mut hd = styled("The Open Studio Handbook\t\tSpring edition", "Header");
    hd.props.borders = Some(Borders {
        bottom: Some(Border { style: BorderStyle::Single, width: 0.5, color: Some(Rgb(0xBF, 0xBF, 0xBF)), space: 4.0 }),
        ..Default::default()
    });
    let hid = d.add_part(PartKind::Header, vec![para_block(hd)]);
    d.last_section.headers.default = Some(hid);
    d
}

/// A block-style letter.
pub fn letter() -> Document {
    let mut d = Document::new();
    let lines: Vec<Paragraph> = vec![
        styled("Your Name", "Title"),
        para("123 Your Street · City, ST 00000 · you@example.com"),
        para(""),
        para(&crate::cmd::insert::format_date("MMMM d, yyyy")),
        para(""),
        para("Recipient Name"),
        para("Title, Company"),
        para("Street Address"),
        para(""),
        para("Dear Recipient,"),
        para(
            "Start with a sentence that says why you are writing. Keep paragraphs short and specific, and close with what you would like to happen next.",
        ),
        para("Thank you for your time."),
        para("Sincerely,"),
        para(""),
        para("Your Name"),
    ];
    d.body = lines.into_iter().map(para_block).collect();
    d
}

/// A one-page résumé.
pub fn resume() -> Document {
    let mut d = Document::new();
    let mut b: Vec<Block> =
        vec![Block::Para(styled("Alex Rivera", "Title")), Block::Para(para("Illustrator · alex@example.com · portfolio.example.com"))];
    for (head, items) in [
        ("Experience", vec![("Lead Illustrator, Harbor Books", "2021 – present"), ("Freelance Illustrator", "2016 – 2021")]),
        ("Education", vec![("BFA Illustration, Coastal College of Art", "2016")]),
        ("Skills", vec![("Ink, gouache, digital painting, book layout, lettering", "")]),
    ] {
        b.push(Block::Para(styled(head, "Heading1")));
        for (what, when) in items {
            let mut p = para(what);
            p.props.tabs = Some(vec![TabStop { pos: 468.0, align: TabAlign::Right, leader: TabLeader::None }]);
            if !when.is_empty() {
                add(&mut p, &format!("\t{when}"), italic());
            }
            b.push(Block::Para(p));
        }
    }
    d.body = b.into_iter().map(std::sync::Arc::new).collect();
    d
}

/// A report with a cover heading and sections.
pub fn report() -> Document {
    let mut d = Document::new();
    let b: Vec<Block> = vec![
        Block::Para(styled("Report Title", "Title")),
        Block::Para(styled("Subtitle or date", "Subtitle")),
        Block::Para(styled("Summary", "Heading1")),
        Block::Para(para("Summarise the findings in two or three sentences.")),
        Block::Para(styled("Background", "Heading1")),
        Block::Para(para("Describe the context and the question the report answers.")),
        Block::Para(styled("Findings", "Heading1")),
        Block::Para(styled("First finding", "Heading2")),
        Block::Para(para("Explain the evidence.")),
        Block::Para(styled("Recommendations", "Heading1")),
        Block::Para(para("List what should happen next.")),
    ];
    d.body = b.into_iter().map(std::sync::Arc::new).collect();
    d
}

/// Kế hoạch bài dạy chuẩn Việt Nam (theo Công văn 5512/BGDĐT-GDTrH, khổ giấy A4,
/// lề Nghị định 30/2020/NĐ-CP, bộ chủ đề `"Pedago Học thuật"`).
pub fn pedago_lesson_plan() -> Document {
    use crate::cmd::design::{PEDAGO_THEME_COLORS, PEDAGO_THEME_NAME, apply_accent, apply_fonts};

    let mut d = Document::new();
    d.core.title = "Kế hoạch bài dạy".into();
    d.core.subject = "Kế hoạch bài dạy theo Công văn 5512/BGDĐT-GDTrH".into();
    d.core.creator = "Pedago Văn bản".into();

    // Khổ giấy A4 (210 × 297 mm) và lề chuẩn Nghị định 30 / giáo dục (trái 30 mm, phải/trên/dưới 20 mm).
    d.last_section.page_w = 595.3;
    d.last_section.page_h = 841.9;
    d.last_section.margin_left = 85.04;
    d.last_section.margin_right = 56.69;
    d.last_section.margin_top = 56.69;
    d.last_section.margin_bottom = 56.69;

    // Chủ đề Pedago Học thuật: Times New Roman, vi-VN và đủ 12 màu OOXML đồng bộ Pedago Office.
    d.styles.default_chr.lang = Some("vi-VN".into());
    d.styles.default_chr.size = Some(13.0);
    apply_fonts(&mut d, "Times New Roman", "Times New Roman");
    apply_accent(&mut d, PEDAGO_THEME_COLORS[4]);
    d.settings.theme_name = PEDAGO_THEME_NAME.into();
    d.settings.theme_colors = PEDAGO_THEME_COLORS.to_vec();

    let text_w = 453.5;
    let primary = CharProps { bold: Some(true), color: Some(TextColor::Rgb(PEDAGO_THEME_COLORS[4])), ..Default::default() };

    let mut num = d.numbering.clone();
    let bullets = num.add_list(ListKind::Bullet);
    d.numbering = num;

    let mut b: Vec<Block> = Vec::new();

    // Phần tiêu đề cơ quan / đơn vị và giáo viên.
    let mut school = Paragraph::new();
    school.props.space_after = Some(2.0);
    add(&mut school, "Trường: ", bold());
    add(&mut school, "........................................................", CharProps::default());
    b.push(Block::Para(school));

    let mut dept = Paragraph::new();
    dept.props.space_after = Some(10.0);
    dept.props.tabs = Some(vec![TabStop { pos: text_w, align: TabAlign::Right, leader: TabLeader::None }]);
    add(&mut dept, "Tổ chuyên môn: ", bold());
    add(&mut dept, "..................................", CharProps::default());
    add(&mut dept, "\tHọ và tên giáo viên: ", bold());
    add(&mut dept, "..................................", CharProps::default());
    b.push(Block::Para(dept));

    // Tiêu đề chính Kế hoạch bài dạy.
    let mut title = styled("KẾ HOẠCH BÀI DẠY", "Title");
    title.props.align = Some(Align::Center);
    title.props.space_before = Some(4.0);
    title.props.space_after = Some(4.0);
    b.push(Block::Para(title));

    let mut subtitle = styled("TÊN BÀI DẠY: [NHẬP TÊN BÀI HỌC]", "Subtitle");
    subtitle.props.align = Some(Align::Center);
    subtitle.props.space_after = Some(10.0);
    b.push(Block::Para(subtitle));

    // Bảng thông tin chung (Môn học, Lớp, Thời lượng, Ngày soạn).
    let meta_rows = [
        ["Thông tin chung", "Nội dung"],
        ["Môn học / Hoạt động giáo dục", "[Nhập tên môn học]"],
        ["Lớp", "[Nhập khối / lớp]"],
        ["Thời lượng thực hiện", "[01 tiết — 45 phút]"],
        ["Ngày soạn", "[Ngày ... tháng ... năm ...]"],
    ];
    let mut meta_table = Table::new(meta_rows.len(), 2, text_w);
    meta_table.props.style = Some("GridTable4AccentBlue".into());
    for (r, row) in meta_rows.iter().enumerate() {
        for (c, txt) in row.iter().enumerate() {
            if let Some(cell) = meta_table.rows.get_mut(r).and_then(|x| x.cells.get_mut(c)) {
                let p = if r == 0 || c == 0 {
                    let mut p = Paragraph::new();
                    add(&mut p, txt, bold());
                    p
                } else {
                    para(txt)
                };
                cell.blocks = vec![para_block(p)];
            }
        }
    }
    if let Some(r) = meta_table.rows.first_mut() {
        r.props.header = true;
    }
    b.push(Block::Table(meta_table));

    // I. MỤC TIÊU
    b.push(Block::Para(styled("I. MỤC TIÊU", "Heading1")));
    for (lead, desc) in [
        (
            "1. Về kiến thức: ",
            "Trình bày được các khái niệm, quy tắc trọng tâm của bài học và mối liên hệ với kiến thức đã học.",
        ),
        (
            "2. Về năng lực: ",
            "Phát triển năng lực tự chủ và tự học, giao tiếp và hợp tác nhóm, giải quyết vấn đề và năng lực đặc thù của môn học.",
        ),
        (
            "3. Về phẩm chất: ",
            "Rèn luyện tinh thần chăm chỉ, trung thực trong học tập, ý thức trách nhiệm và tôn trọng ý kiến tập thể.",
        ),
    ] {
        let mut p = Paragraph::new();
        add(&mut p, lead, bold());
        add(&mut p, desc, CharProps::default());
        b.push(Block::Para(p));
    }

    // II. THIẾT BỊ DẠY HỌC VÀ HỌC LIỆU
    b.push(Block::Para(styled("II. THIẾT BỊ DẠY HỌC VÀ HỌC LIỆU", "Heading1")));
    for (lead, desc) in [
        ("Đối với giáo viên: ", "Kế hoạch bài dạy, bài trình chiếu, phiếu học tập, bảng kiểm và tiêu chí đánh giá."),
        ("Đối với học sinh: ", "Sách giáo khoa, vở ghi, dụng cụ học tập và nội dung chuẩn bị theo yêu cầu của giáo viên."),
    ] {
        let mut p = Paragraph::new().styled("ListParagraph");
        add(&mut p, lead, bold());
        add(&mut p, desc, CharProps::default());
        p.props.numbering = Some(NumRef { num: bullets, level: 0 });
        b.push(Block::Para(p));
    }

    // III. TIẾN TRÌNH DẠY HỌC
    b.push(Block::Para(styled("III. TIẾN TRÌNH DẠY HỌC", "Heading1")));

    let mut summary_intro = Paragraph::new();
    add(&mut summary_intro, "Bảng tóm tắt phân bổ thời gian các hoạt động dạy học:", primary);
    b.push(Block::Para(summary_intro));

    let plan_rows = [
        ["Hoạt động", "Mục tiêu chính", "Sản phẩm dự kiến", "Thời gian"],
        ["Hoạt động 1: Xác định vấn đề / Mở đầu", "Tạo hứng thú, kết nối kiến thức nền", "Câu trả lời gợi mở của học sinh", "05 phút"],
        ["Hoạt động 2: Hình thành kiến thức mới", "Khám phá khái niệm, quy tắc cốt lõi", "Phiếu học tập và nội dung ghi bảng", "20 phút"],
        ["Hoạt động 3: Luyện tập", "Củng cố kiến thức qua bài tập mẫu", "Bài giải cá nhân / thảo luận nhóm", "12 phút"],
        ["Hoạt động 4: Vận dụng", "Giải quyết tình huống thực tiễn", "Sản phẩm thực hành hoặc báo cáo ngắn", "08 phút"],
    ];
    let mut plan_table = Table::new(plan_rows.len(), 4, text_w);
    plan_table.props.style = Some("GridTable4AccentBlue".into());
    for (r, row) in plan_rows.iter().enumerate() {
        for (c, txt) in row.iter().enumerate() {
            if let Some(cell) = plan_table.rows.get_mut(r).and_then(|x| x.cells.get_mut(c)) {
                cell.blocks = vec![para_block(para(txt))];
            }
        }
    }
    if let Some(r) = plan_table.rows.first_mut() {
        r.props.header = true;
    }
    b.push(Block::Table(plan_table));

    let activities = [
        (
            "1. Hoạt động 1: Xác định vấn đề / Mở đầu (05 phút)",
            "Huy động kiến thức nền, tạo tâm thế hứng thú và xác định nhiệm vụ trọng tâm của bài học.",
            "Học sinh quan sát tình huống gợi mở hoặc trả lời câu hỏi khởi động ngắn.",
            "Câu trả lời miệng hoặc ghi nhanh các dự đoán ban đầu của học sinh.",
            "Bước 1: Chuyển giao nhiệm vụ; Bước 2: Thực hiện nhiệm vụ; Bước 3: Báo cáo, thảo luận; Bước 4: Kết luận, dẫn dắt vào bài mới.",
        ),
        (
            "2. Hoạt động 2: Hình thành kiến thức mới (20 phút)",
            "Giúp học sinh tự khám phá, phân tích và nắm vững nội dung cốt lõi của bài học.",
            "Học sinh đọc tài liệu, hoàn thành phiếu học tập theo cặp hoặc nhóm nhỏ.",
            "Phiếu học tập hoàn chỉnh và phần tóm tắt kiến thức trọng tâm trong vở ghi.",
            "Bước 1: Chuyển giao nhiệm vụ; Bước 2: Học sinh thảo luận nhóm; Bước 3: Đại diện nhóm trình bày, phản biện; Bước 4: Giáo viên chuẩn hóa kiến thức.",
        ),
        (
            "3. Hoạt động 3: Luyện tập (12 phút)",
            "Củng cố, khắc sâu kiến thức vừa hình thành thông qua hệ thống câu hỏi và bài tập áp dụng.",
            "Học sinh hoàn thành bài tập cơ bản và nhận xét chéo kết quả thực hiện.",
            "Lời giải chính xác của học sinh đối với các bài tập luyện tập trên lớp.",
            "Bước 1: Giao hệ thống bài tập; Bước 2: Học sinh làm bài cá nhân; Bước 3: Chữa bài, nhận xét; Bước 4: Tổng kết lỗi thường gặp và cách khắc phục.",
        ),
        (
            "4. Hoạt động 4: Vận dụng (08 phút)",
            "Vận dụng kiến thức, kỹ năng đã học để giải quyết tình huống gắn với thực tiễn đời sống.",
            "Học sinh đề xuất phương án xử lý tình huống mở hoặc nhiệm vụ thực hành tại nhà.",
            "Sản phẩm vận dụng ngắn, sơ đồ tư duy hoặc báo cáo nộp ở tiết học tiếp theo.",
            "Bước 1: Nêu tình huống thực tiễn; Bước 2: Học sinh trao đổi ý tưởng; Bước 3: Chia sẻ phương án tiêu biểu; Bước 4: Dặn dò và hướng dẫn tự học.",
        ),
    ];

    for (heading, goal, content, product, org) in activities {
        b.push(Block::Para(styled(heading, "Heading2")));
        for (lead, body) in [
            ("a) Mục tiêu: ", goal),
            ("b) Nội dung: ", content),
            ("c) Sản phẩm: ", product),
            ("d) Tổ chức thực hiện: ", org),
        ] {
            let mut p = Paragraph::new();
            add(&mut p, lead, bold());
            add(&mut p, body, CharProps::default());
            b.push(Block::Para(p));
        }
    }

    d.body = b.into_iter().map(std::sync::Arc::new).collect();

    // Chân trang đánh số trang căn giữa ("Trang <PAGE>").
    let mut footer = Paragraph::new().styled("Footer");
    footer.props.align = Some(Align::Center);
    add(&mut footer, "Trang ", CharProps::default());
    let at = footer.len();
    let _ = footer.insert_object(
        at,
        InlineObject::Field { instr: "PAGE".into(), result: "1".into(), locked: false, dirty: false, code: false, form: String::new() },
        &CharProps::default(),
    );
    let fid = d.add_part(PartKind::Footer, vec![para_block(footer)]);
    d.last_section.footers.default = Some(fid);
    d
}

#[cfg(test)]
mod tests {
    use std::io::Read;

    use serde_json::json;

    use super::*;
    use crate::Session;
    use crate::cmd::design::{PEDAGO_THEME_COLORS, PEDAGO_THEME_NAME};

    #[test]
    fn samples_are_valid() {
        assert_eq!(sample_document().word_count(), 361);
        for d in [sample_document(), letter(), resume(), report(), pedago_lesson_plan()] {
            assert!(d.word_count() > 5);
            let l = wordcraft_layout::layout(&d, &mut wordcraft_layout::LayoutCache::new(), &Default::default());
            assert!(!l.pages.is_empty());
        }
    }

    #[test]
    fn pedago_lesson_plan_and_theme_roundtrip_docx() {
        let expected_hex = [
            ("dk1", "111827"),
            ("lt1", "FFFFFF"),
            ("dk2", "1B3A6B"),
            ("lt2", "F1F5F9"),
            ("accent1", "1F4E8C"),
            ("accent2", "B45309"),
            ("accent3", "0F766E"),
            ("accent4", "2563EB"),
            ("accent5", "B91C1C"),
            ("accent6", "6D28D9"),
            ("hlink", "1D4ED8"),
            ("folHlink", "5B21B6"),
        ];

        // 1) `file.new {"template": "giao_an"}` builds the A4 CV 5512 Vietnamese lesson plan.
        let mut session = Session::new(Document::new());
        session.run("file.new", &json!({"template": "giao_an"})).unwrap();
        let doc = &session.doc;
        assert!((doc.last_section.page_w - 595.3).abs() < 0.05);
        assert!((doc.last_section.page_h - 841.9).abs() < 0.05);
        assert!((doc.last_section.margin_left - 85.04).abs() < 0.05);
        assert!((doc.last_section.margin_right - 56.69).abs() < 0.05);
        assert!((doc.last_section.margin_top - 56.69).abs() < 0.05);
        assert!((doc.last_section.margin_bottom - 56.69).abs() < 0.05);
        assert_eq!(doc.styles.default_chr.lang.as_deref(), Some("vi-VN"));
        assert_eq!(doc.settings.major_font, "Times New Roman");
        assert_eq!(doc.settings.minor_font, "Times New Roman");
        assert_eq!(doc.settings.theme_name, PEDAGO_THEME_NAME);
        assert_eq!(doc.settings.theme_colors.as_slice(), &PEDAGO_THEME_COLORS);
        let plain = doc.plain_text(wordcraft_doc::StoryRef::Body);
        assert!(plain.contains("KẾ HOẠCH BÀI DẠY"));
        assert!(plain.contains("I. MỤC TIÊU"));
        assert!(plain.contains("II. THIẾT BỊ DẠY HỌC VÀ HỌC LIỆU"));
        assert!(plain.contains("III. TIẾN TRÌNH DẠY HỌC"));
        assert!(doc.last_section.footers.default.is_some());

        // Round-trip `.docx` and inspect `word/theme/theme1.xml` directly.
        let bytes = wordcraft_docx::write(doc).unwrap();
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
        let mut theme_xml = String::new();
        archive.by_name("word/theme/theme1.xml").unwrap().read_to_string(&mut theme_xml).unwrap();
        assert!(theme_xml.contains(PEDAGO_THEME_NAME), "theme1.xml missing theme name: {theme_xml}");
        assert!(theme_xml.contains("Times New Roman"), "theme1.xml missing Times New Roman");
        for (slot, hex) in expected_hex {
            let needle = format!("<a:{slot}><a:srgbClr val=\"{hex}\"/></a:{slot}>");
            assert!(theme_xml.contains(&needle), "theme1.xml missing {needle}");
        }
        let reloaded = wordcraft_docx::read(&bytes).unwrap();
        assert_eq!(reloaded.settings.theme_name, PEDAGO_THEME_NAME);
        assert_eq!(reloaded.settings.theme_colors.as_slice(), &PEDAGO_THEME_COLORS);
        assert_eq!(reloaded.settings.major_font, "Times New Roman");
        assert_eq!(reloaded.settings.minor_font, "Times New Roman");

        // 2) `design.theme {"name": "Pedago Học thuật"}` on a blank document writes all 12 Pedago colours.
        let mut themed = Session::new(Document::new());
        themed.run("design.theme", &json!({"name": "Pedago Học thuật"})).unwrap();
        assert_eq!(themed.doc.settings.theme_name, PEDAGO_THEME_NAME);
        assert_eq!(themed.doc.settings.theme_colors.as_slice(), &PEDAGO_THEME_COLORS);
        assert_eq!(themed.doc.settings.major_font, "Times New Roman");
        assert_eq!(themed.doc.settings.minor_font, "Times New Roman");
        let themed_bytes = wordcraft_docx::write(&themed.doc).unwrap();
        let mut themed_zip = zip::ZipArchive::new(std::io::Cursor::new(&themed_bytes)).unwrap();
        let mut themed_xml = String::new();
        themed_zip.by_name("word/theme/theme1.xml").unwrap().read_to_string(&mut themed_xml).unwrap();
        for (slot, hex) in expected_hex {
            let needle = format!("<a:{slot}><a:srgbClr val=\"{hex}\"/></a:{slot}>");
            assert!(themed_xml.contains(&needle), "themed theme1.xml missing {needle}");
        }
        let themed_reloaded = wordcraft_docx::read(&themed_bytes).unwrap();
        assert_eq!(themed_reloaded.settings.theme_colors.as_slice(), &PEDAGO_THEME_COLORS);

        // 3) Switching away from Pedago resets non-accent slots to THEME_COLORS (no color leak).
        themed.run("design.theme", &json!({"name": "Studio"})).unwrap();
        assert_eq!(themed.doc.settings.theme_name, "Studio");
        assert_eq!(&themed.doc.settings.theme_colors[..4], &wordcraft_doc::THEME_COLORS[..4]);
        assert_eq!(&themed.doc.settings.theme_colors[10..12], &wordcraft_doc::THEME_COLORS[10..12]);
        themed.run("design.theme", &json!({"name": "Pedago Học thuật"})).unwrap();
        themed.run("design.themeColors", &json!({"name": "Studio"})).unwrap();
        assert_eq!(&themed.doc.settings.theme_colors[..4], &wordcraft_doc::THEME_COLORS[..4]);
        assert_eq!(&themed.doc.settings.theme_colors[10..12], &wordcraft_doc::THEME_COLORS[10..12]);
    }
}
