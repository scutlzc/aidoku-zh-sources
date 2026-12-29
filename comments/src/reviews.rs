// Only the reviews embedded by the publisher are public on guest pages.
fn fetch(q: Query) -> Result<CommentPage> {
	let key = numeric(&q.manga_key)?;
	#[cfg(any(feature = "comments_bilimanga", feature = "comments_bilicomic"))]
	let url = format!("https://www.bilimanga.net/detail/{key}.html");
	#[cfg(feature = "comments_bilinovel")]
	let url = format!("https://www.bilinovel.com/novel/{key}.html");
	#[cfg(feature = "comments_linovelib")]
	let url = crate::helper::manga_url(crate::helper::base_url(), &key.to_string());
	let doc = desktop(&url)?;
	let list = doc
		.select_first("#book-commnet-list-container")
		.ok_or_else(|| error!("Review list unavailable"))?;
	let mut comments = Vec::new();
	for row in list.select(".review-item").into_iter().flatten() {
		let body = row
			.select_first(".book-comment-p")
			.ok_or_else(|| error!("Missing review body"))?;
		let text = body.text().unwrap_or_default();
		if text.is_empty() {
			continue;
		}
		let id = row
			.select_first("a.book-layout")
			.and_then(|a| a.attr("href"))
			.ok_or_else(|| error!("Missing review id"))?;
		comments.push(Item {
			id,
			text,
			author: field(&row, ".book-meta-l"),
			date: Some(field(&row, ".book-comment-time")),
			concealed: body.attr("data-netabare").as_deref() == Some("true")
				|| row.select_first(".ispoiler").is_some(),
			..Default::default()
		});
	}
	Ok(CommentPage {
		comments,
		website: Some(url),
		has_more: false,
	})
}
