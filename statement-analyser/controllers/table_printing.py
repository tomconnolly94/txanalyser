#!/usr/bin/python

# external imports
from tabulate import tabulate

# table styles
table_headers = "firstrow"
table_tablefmt = ""


def print_categorised_transaction_summary(known_vendors: dict):
    print("Summary of categorised transactions:")

    categorised_summary_table = [["Amount", "Category"]]

    for vendor, total in known_vendors.items():
        categorised_summary_table.append([total, vendor])

    print(
        tabulate(
            categorised_summary_table,
            headers=table_headers,
            tablefmt=table_tablefmt,
        )
    )


def print_transaction_group_table(
    transaction_group_table: list, transaction_group_table_group: str
):
    print(f"Transaction group table group={transaction_group_table_group}")

    print(
        tabulate(
            transaction_group_table,
            headers=table_headers,
            tablefmt=table_tablefmt,
        )
    )


def print_transaction_table(transaction_table: list):
    print(
        tabulate(
            transaction_table,
            headers=table_headers,
            tablefmt=table_tablefmt,
        )
    )
