def clean_text(text):
    """Trim the ends and fold every run of white space to one space."""
    return " ".join(text.split())
