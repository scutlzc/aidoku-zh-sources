fn fetch(q: Query) -> Result<CommentPage> {
	let key = numeric(&q.manga_key)?;
	let website = crate::helper::manga_url(&q.manga_key);
	let url = format!(
		"{}/index.php/api/comment/lists?mid={key}&page={}",
		crate::helper::BASE_URL,
		q.page
	);
	let data = json(url, &website)?;
	if count(&data["code"]) != 1 {
		bail!("Could not load comments");
	}
	let doc = aidoku::imports::html::Html::parse_fragment(value(&data["html"]))?;
	let pages = doc
		.select_first(".mint-comment-pagination")
		.and_then(|p| p.attr("data-comment-pages"))
		.and_then(|s| s.parse::<u32>().ok())
		.ok_or_else(|| error!("Missing pagination"))?;
	let mut comments = Vec::new();
	for row in doc.select("article.mint-comment").into_iter().flatten() {
		let text = field(&row, "p");
		if text.is_empty() {
			continue;
		}
		comments.push(Item {
			id: format!("{}:{}", q.page, comments.len()),
			author: field(&row, "strong"),
			text,
			date: Some(field(&row, "time")),
			..Default::default()
		});
	}
	Ok(CommentPage {
		comments,
		website: Some(website),
		has_more: q.page < pages,
	})
}
