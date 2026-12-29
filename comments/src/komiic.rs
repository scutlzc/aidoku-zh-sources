fn fetch(q: Query) -> Result<CommentPage> {
	let key = numeric(&q.manga_key)?;
	let offset = (q.page - 1)
		.checked_mul(30)
		.ok_or_else(|| error!("Invalid page"))?;
	let query = "query getMessagesByComicId($comicId: ID!, $pagination: Pagination!) { getMessagesByComicId(comicId: $comicId, pagination: $pagination) { id account { nickname } message deleted dateCreated replyTo { deleted account { nickname } } } }";
	let vars = serde_json::json!({"comicId": key.to_string(), "pagination": {"limit":30, "offset":offset, "orderBy":"DATE_UPDATED", "asc":false}});
	#[cfg(feature = "comments_komiic")]
	let response = crate::KomiicSource::query(
		serde_json::json!({"operationName":"getMessagesByComicId","query":query,"variables":vars}),
	)?;
	#[cfg(feature = "comments_komiic2")]
	let response: Value = serde_json::from_str(&crate::gql(query, &vars.to_string())?)
		.map_err(|_| error!("Invalid GraphQL response"))?;
	let list = response["data"]["getMessagesByComicId"]
		.as_array()
		.ok_or_else(|| error!("Messages unavailable"))?;
	let mut comments = Vec::new();
	for row in list {
		let mut text = value(&row["message"]);
		if row["deleted"] == true || text.is_empty() {
			continue;
		}
		let reply = &row["replyTo"];
		if let Some(user) = reply["account"]["nickname"]
			.as_str()
			.filter(|_| reply["deleted"] != true)
		{
			text = format!("@{user} {text}");
		}
		comments.push(Item {
			id: value(&row["id"]),
			author: value(&row["account"]["nickname"]),
			date: Some(value(&row["dateCreated"])),
			text,
			..Default::default()
		});
	}
	Ok(CommentPage {
		comments,
		website: Some(format!("https://komiic.com/comic/{key}")),
		has_more: list.len() == 30,
	})
}
