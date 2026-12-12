from blog.store.posts import all_posts


def rank_posts(posts):
    """Longer posts first; the newest first on a tie."""
    return sorted(posts, key=lambda post: (-len(post.body), -post.id))


def build_feed(store, limit=10):
    posts = rank_posts(all_posts(store))[:limit]
    return [{"id": p.id, "title": p.title, "body": p.excerpt()} for p in posts]
