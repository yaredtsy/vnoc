from blog.models.post import Post
from blog.store.posts import get_post, save_post, search_posts
from blog.text import clean_text


def create_post(store, data):
    post = Post(
        store.next_id("post"),
        data["author_id"],
        clean_text(data["title"]),
        clean_text(data["body"]),
    )
    return save_post(store, post).to_dict()


def update_post(store, data):
    post = get_post(store, data["id"])
    post.title = clean_text(data.get("title", post.title))
    post.body = clean_text(data.get("body", post.body))
    return post.to_dict()


def show_post(store, data):
    post = get_post(store, data["id"])
    return {"id": post.id, "title": post.title, "body": post.body}


def find_posts(store, data):
    return [post.to_dict() for post in search_posts(store, data["word"])]


def posts_router(store):
    return {
        ("POST", "/posts"): lambda data: create_post(store, data),
        ("PUT", "/posts"): lambda data: update_post(store, data),
        ("GET", "/posts"): lambda data: show_post(store, data),
        ("GET", "/posts/find"): lambda data: find_posts(store, data),
    }
