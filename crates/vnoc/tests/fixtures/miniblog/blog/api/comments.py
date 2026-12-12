from blog.models.comment import Comment
from blog.store.comments import comments_for, save_comment
from blog.store.posts import get_post
from blog.text import clean_text


def create_comment(store, data):
    if get_post(store, data["post_id"]) is None:
        raise KeyError("no such post")
    comment = Comment(
        store.next_id("comment"),
        data["post_id"],
        data["author_id"],
        clean_text(data["message"]),
    )
    return save_comment(store, comment).to_dict()


def list_comments(store, data):
    return [c.to_dict() for c in comments_for(store, data["post_id"])]


def comments_router(store):
    return {
        ("POST", "/comments"): lambda data: create_comment(store, data),
        ("GET", "/comments"): lambda data: list_comments(store, data),
    }
