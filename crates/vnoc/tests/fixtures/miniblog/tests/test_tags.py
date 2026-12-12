from blog.models.post import Post
from blog.models.tag import Tag, tag_post


def test_tag_post():
    post = tag_post(Post(1, 1, "Hello", "first post"), "news")
    tag_post(post, "news")
    assert post.tags == ["news"]
    assert Tag(1, "news").name == "news"
