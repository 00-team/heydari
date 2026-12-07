use super::*;

#[derive(serde::Deserialize, serde::Serialize)]
struct BlogBase {
    id: i64,
    slug: String,
    author: Option<i64>,
    project: i64,
    category: i64,
    created_at: i64,
    updated_at: i64,
    publish_at: Option<i64>,
    title: String,
    detail: String,
    read_time: i64,
    thumbnail_url: Option<String>,
}

#[derive(serde::Deserialize, serde::Serialize)]
struct Blog {
    #[serde(flatten)]
    base: BlogBase,
    html: String,
}

#[derive(serde::Deserialize, serde::Serialize)]
struct BlogItemCat {
    blog: BlogBase,
    category: BlogCatTag,
}

#[derive(serde::Deserialize, serde::Serialize)]
struct BlogSsrListResult {
    blogs: Vec<BlogItemCat>,
    category: Option<BlogCatTag>,
    tag: Option<BlogCatTag>,
    body: String,
}

#[derive(serde::Deserialize, serde::Serialize)]
struct BlogSsrResult {
    blog: Blog,
    category: BlogCatTag,
    body: String,
}

#[derive(serde::Deserialize, serde::Serialize)]
struct BlogCatTag {
    id: i64,
    slug: String,
    project: i64,
    label: String,
    detail: String,
    count: i64,
}

#[get("/blogs")]
async fn r_blogs(
    user: Option<User>, q: Query<ListInput>, state: Data<AppState>,
) -> Response {
    let tmpl = state.env.get_template("blogs/index.html")?;

    let conf = Config::get();
    let mut url = conf.simurgh_url(["blogs", "ssr"]);
    url.query_pairs_mut().append_pair("page", &q.page.to_string());

    let Some(res) = conf.simurgh_get::<BlogSsrListResult>(url).await else {
        return super::not_found(user, state).await;
    };

    let result = tmpl.render(context! {
        data => res,
        user => user,
    })?;
    Ok(HttpResponse::Ok().content_type(ContentType::html()).body(result))
}

#[get("/blogs/categories/{slug}")]
async fn r_categories(
    user: Option<User>, q: Query<ListInput>, path: Path<(String,)>,
    state: Data<AppState>,
) -> Response {
    let tmpl = state.env.get_template("blogs/index.html")?;

    let conf = Config::get();
    let mut url = conf.simurgh_url(["blogs", "ssr"]);
    url.query_pairs_mut()
        .append_pair("page", &q.page.to_string())
        .append_pair("category", &path.0);

    let Some(res) = conf.simurgh_get::<BlogSsrListResult>(url).await else {
        return super::not_found(user, state).await;
    };

    let result = tmpl.render(context! {
        data => res,
        user => user,
    })?;
    Ok(HttpResponse::Ok().content_type(ContentType::html()).body(result))
}

#[get("/blogs/tags/{slug}")]
async fn r_tags(
    user: Option<User>, q: Query<ListInput>, path: Path<(String,)>,
    state: Data<AppState>,
) -> Response {
    let tmpl = state.env.get_template("blogs/index.html")?;

    let conf = Config::get();
    let mut url = conf.simurgh_url(["blogs", "ssr"]);
    url.query_pairs_mut()
        .append_pair("page", &q.page.to_string())
        .append_pair("tag", &path.0);

    let Some(res) = conf.simurgh_get::<BlogSsrListResult>(url).await else {
        return super::not_found(user, state).await;
    };

    let result = tmpl.render(context! {
        data => res,
        user => user,
    })?;
    Ok(HttpResponse::Ok().content_type(ContentType::html()).body(result))
}

#[get("/blogs/{slug}")]
async fn r_blog(
    user: Option<User>, path: Path<(String,)>, state: Data<AppState>,
) -> Response {
    let tmpl = state.env.get_template("blog/index.html")?;

    let conf = Config::get();
    let url = conf.simurgh_url(["blogs", "ssr", &path.0]);
    let Some(res) = conf.simurgh_get::<BlogSsrResult>(url).await else {
        return super::not_found(user, state).await;
    };

    let result = tmpl.render(context! {
        blog_body => res.body,
        blog => res.blog,
        category => res.category,
        user => user
    })?;
    Ok(HttpResponse::Ok().content_type(ContentType::html()).body(result))
}
