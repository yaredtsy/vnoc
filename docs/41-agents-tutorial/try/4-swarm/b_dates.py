def days_in_month(month, year):
    """How many days a month has. Months are 1 to 12."""
    if month == 2:
        leap = year % 4 == 0
        return 29 if leap else 28
    return 30 if month in (4, 6, 9, 11) else 31
