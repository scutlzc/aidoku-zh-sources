fn plain(html: &Value) -> Result<String> {
	Ok(aidoku::imports::html::Html::parse_fragment(value(html))?
		.select_first("body")
		.and_then(|b| b.text())
		.unwrap_or_default())
}

fn fetch(q: Query) -> Result<CommentPage> {
	let key = numeric(&q.manga_key)?;
	let page = parent_page(&q)?;
	let website = format!("https://yandanshe.org/book/{key}/");
	let request = Request::post("https://yandanshe.org/api/new_comments.php")?
		.header(
			"Content-Type",
			"application/x-www-form-urlencoded; charset=UTF-8",
		)
		.header("X-Requested-With", "XMLHttpRequest")
		.header("Referer", &website)
		.body(format!("action=show&articleid={key}&page={page}&limit=20"));
	let raw = discussion_request(request)?.string()?;
	let data: Value = serde_json::from_str(&raw).map_err(|_| error!("Invalid comment response"))?;
	let mut list = data["data"]
		.as_array()
		.ok_or_else(|| error!("请先在图源设置中登录评论区"))?;
	if let Some(id) = &q.parent_id {
		list = list
			.iter()
			.find(|r| format!("{page}:{}", value(&r["id"])) == *id)
			.and_then(|r| r["replies"].as_array())
			.ok_or_else(|| error!("Reload comments"))?;
	}
	let mut comments = Vec::new();
	for row in list {
		let text = plain(&row["content_html"])?;
		if text.is_empty() {
			continue;
		}
		comments.push(Item {
			id: format!("{page}:{}", value(&row["id"])),
			author: plain(&row["username_html"])?,
			date: row["time"].as_str().map(String::from),
			text,
			reply_count: if q.parent_id.is_none() {
				row["replies"].as_array().map_or(0, |v| v.len() as u32)
			} else {
				0
			},
			..Default::default()
		});
	}
	Ok(CommentPage {
		comments,
		website: Some(website),
		has_more: q.parent_id.is_none() && page < count(&data["pagination"]["total_pages"]),
	})
}
