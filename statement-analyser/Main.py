#!/usr/bin/python

# external imports
import csv
from datetime import datetime
from decimal import Decimal
import sys, os
from tabulate import tabulate

# internal imports
from controllers.pub_controller import get_pub_names
from controllers.table_printing import (
    print_categorised_transaction_summary,
    print_transaction_group_table,
    print_transaction_table,
)
from controllers.transaction_builder import (
    getTransactionFromTransactionRowAmex,
    getTransactionFromTransactionRowStarling,
)
from data_types.transaction import Transaction
from graphics.pie_chart_controller import draw_pie_chart
from config.vendor_groups import vendor_groups


##### Control panel #####

display_transaction_table = True
display_categorised_transaction_summary = True
transaction_group_table_group = "Other"  # disable by setting to empty string
show_pie_chart = True

##### Control panel #####


def find_transaction_group_name(
    transaction_vendor: str, vendor_groups: dict
) -> str:
    for group_name, vendor_list in vendor_groups.items():
        for vendor in vendor_list:
            if vendor.lower() in transaction_vendor:
                if group_name == "Pubs":
                    pass
                return group_name
    return "Other"


def main():
    if len(sys.argv) < 1:
        print(
            "Please provide transaction files as the arguments to this script"
        )

    script_args = sys.argv[1:]
    transaction_files = [arg for arg in script_args if os.path.isfile(arg)]

    known_vendors = {vendor_group: 0 for vendor_group in vendor_groups.keys()}
    vendor_groups["Pubs"] += get_pub_names()

    total_payments = Decimal(0)
    transaction_count = 0
    transaction_group_table = [
        ["Tx no", "Tx source", "Tx group", "Value", "Tx description", "Tx date"]
    ]
    earliest_transaction_date = None
    latest_transaction_date = None

    for transaction_file in transaction_files:

        earliest_transaction_date_from_file = None
        latest_transaction_date_from_file = None
        transaction_table = [
            ["Tx no", "Tx group", "Value", "Tx description", "Tx date"]
        ]

        with open(transaction_file) as csv_file:

            csv_reader = csv.reader(csv_file, delimiter=",")
            next(csv_reader, None)
            print(f"Processing {transaction_file}")
            row_count = 0

            for row in csv_reader:
                if "StarlingStatement" in transaction_file:
                    transaction: Transaction = (
                        getTransactionFromTransactionRowStarling(row)
                    )
                else:
                    transaction: Transaction = (
                        getTransactionFromTransactionRowAmex(row)
                    )

                if "payment received" in transaction.getVendor():
                    continue  # skip over amex bill payments
                transaction_count += 1
                row_count += 1

                latest_transaction_date_from_file = (
                    transaction.getDate()
                    if not latest_transaction_date_from_file
                    or latest_transaction_date_from_file < transaction.getDate()
                    else latest_transaction_date_from_file
                )
                earliest_transaction_date_from_file = (
                    transaction.getDate()
                    if not earliest_transaction_date_from_file
                    or earliest_transaction_date_from_file
                    > transaction.getDate()
                    else earliest_transaction_date_from_file
                )

                transaction_group_name = find_transaction_group_name(
                    transaction_vendor=transaction.getVendor(),
                    vendor_groups=vendor_groups,
                )
                known_vendors[transaction_group_name] += transaction.getValue()

                total_payments += transaction.getValue()
                transaction_table.append(
                    [
                        row_count,
                        transaction_group_name,
                        transaction.getValue(),
                        transaction.getVendor(),
                        transaction.getDate(),
                    ]
                )
                if transaction_group_table_group == transaction_group_name:
                    transaction_group_table.append(
                        [
                            row_count,
                            os.path.basename(transaction_file),
                            transaction_group_name,
                            transaction.getValue(),
                            transaction.getVendor(),
                            transaction.getDate(),
                        ]
                    )

            latest_transaction_date = (
                latest_transaction_date_from_file
                if not latest_transaction_date
                or latest_transaction_date < latest_transaction_date_from_file
                else latest_transaction_date
            )
            earliest_transaction_date = (
                earliest_transaction_date_from_file
                if not earliest_transaction_date
                or earliest_transaction_date
                > earliest_transaction_date_from_file
                else earliest_transaction_date
            )

            if display_transaction_table:
                print_transaction_table(transaction_table)

            print(
                f"Processed {row_count} transactions from {transaction_file} "
                f"covering a period from {earliest_transaction_date_from_file} to "
                f"{latest_transaction_date_from_file}"
            )

    print(f"Processed a total of {transaction_count} transactions")

    if display_categorised_transaction_summary:
        print_categorised_transaction_summary(known_vendors)

    if transaction_group_table_group:
        print_transaction_group_table(
            transaction_group_table, transaction_group_table_group
        )

    # if we are doing transactions from multiple banks we assume one is a current
    # account with a credit card payment and one is a credit card, therefore we
    # remove the credit card to avoid duplicating transactions, this can be more
    # intelligent surely
    if len(transaction_files) > 1:
        known_vendors = {
            key: val
            for key, val in known_vendors.items()
            if "Credit cards" not in key
        }
    if show_pie_chart:
        draw_pie_chart(
            known_vendors=known_vendors,
            total_payments=total_payments,
            earliest_transaction_date=earliest_transaction_date,
            latest_transaction_date=latest_transaction_date,
        )


if __name__ == "__main__":
    main()
