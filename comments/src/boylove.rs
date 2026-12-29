fn fetch(q: Query) -> Result<CommentPage> {
	let key = numeric(&q.manga_key)?;
	let website = format!("https://boylove.cc/home/book/index/id/{key}");
	let (method, params) = match &q.parent_id {
		Some(id) => ("getSubComment", format!("comment_id={}", numeric(id)?)),
		None => ("getComment", "loadMod=hot".to_string()),
	};
	let raw = Request::post(format!("https://boylove.cc/home/api/{method}"))?
		.header(
			"Content-Type",
			"application/x-www-form-urlencoded; charset=UTF-8",
		)
		.header("X-Requested-With", "XMLHttpRequest")
		.header("Referer", &website)
		.body(format!(
			"manhua_id={key}&{params}&page={}&force=false",
			q.page - 1
		))
		.string()?;
	let response: Value = serde_json::from_str(&raw).map_err(|_| error!("Comments unavailable"))?;
	if response["msg"] == "暫無留言" || response["msg"] == "暂无留言" {
		return Ok(CommentPage {
			website: Some(website),
			..Default::default()
		});
	}
	let data = &response["result"];
	let list = data["list"]
		.as_array()
		.ok_or_else(|| error!("Missing comments"))?;
	let mut comments = Vec::new();
	for row in list {
		let text = value(&row["content"]);
		if text.is_empty() {
			continue;
		}
		let mut author = value(&row["nickname"]);
		if author.is_empty() {
			author = value(&row["username"]);
		}
		comments.push(Item {
			id: value(&row["id"]),
			author,
			text,
			date: Some(value(&row["created_at"])),
			reply_count: if q.parent_id.is_none() {
				count(&row["reply_count"])
			} else {
				0
			},
			..Default::default()
		});
	}
	Ok(CommentPage {
		comments,
		website: Some(website),
		has_more: !list.is_empty() && count(&data["is_last"]) == 0,
	})
}
