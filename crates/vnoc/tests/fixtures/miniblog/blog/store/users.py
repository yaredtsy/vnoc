def save_user(store, user):
    store.put("user", user)
    return user


def get_user(store, id):
    return store.get("user", id)
