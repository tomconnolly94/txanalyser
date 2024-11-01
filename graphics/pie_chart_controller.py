#!/usr/bin/python

# external imports
from matplotlib import pyplot as plt
from datetime import datetime
from matplotlib.dates import relativedelta
from decimal import Decimal


def draw_pie_chart(
    known_vendors: dict,
    total_payments: Decimal,
    earliest_transaction_date,
    latest_transaction_date,
) -> None:

    # Creating dataset
    labels = [
        f"{vendor_group} (£{round(total, 2)})"
        for vendor_group, total in known_vendors.items()
        if total > 0
    ]

    data = [value for value in known_vendors.values() if value > 0]

    # Creating plot
    plt.figure(figsize=(10, 7))  # specifies size of window
    plt.pie(data, labels=labels)
    plt.title(
        f"Spending from  {earliest_transaction_date} "
        f"to {latest_transaction_date} (£{total_payments})"
    )

    # show plot
    plt.show()
