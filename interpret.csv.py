#!/usr/bin/python

import csv
from datetime import datetime
from decimal import Decimal
from dateutil.relativedelta import relativedelta
from matplotlib import pyplot as plt
import numpy as np
import sys, os
from tabulate import tabulate


##### Control panel #####

print_transaction_table = False
print_categorised_transaction_summary = False
transaction_group_table_group = "Other"
show_pie_chart = False

# table styles
table_headers = "firstrow"
table_tablefmt = ""

##### Control panel #####


if len(sys.argv) < 1:
    print("Please provide transaction files as the arguments to this script")

script_args = sys.argv[1:]

transaction_files = [arg for arg in script_args if os.path.isfile(arg)]


vendor_groups = {
    "Tesco": [
        "Tesco",
    ],
    "Lidl": [
        "Lidl",
    ],
    "Other Supermarkets": [
        "Sainsbury's",
        "Co-op",
        "Iceland",
        "Superdrug",
    ],
    "Transport": ["TFL", "Trainline", "OYSTERCARD"],
    "Tickets": [
        "ticketmaster",
        "wayaheadgro",
        "o2 brixton ac",
        "islington assembly hall",
        "tickets - tickets",
    ],
    "Other": ["dacian barbers", "interest earned", "one stop express"],
    "Food delivery/fast food": [
        "just eat",
        "deliveroo",
        "roosters corner",
        "taste more - taste more",
    ],
    "Shopping delivery": ["SCA INVESTMENTS LIMITED", "hellofresh"],
    "Clothes": ["topman", "h&m", "uniqlo", "sportsdirect"],
    "Homeware": ["john lewis"],
    "Coffee": ["costa", "starbucks", "CAFFE NERO", "coffeestudio claph"],
    "Credit cards": ["american exp"],
    "Income": ["splunk services"],
    "Savings/Investments": ["me marcus ea", "Trading TwoOneTwo"],
    "My other accounts": ["me - revolut £"],
    "Restaurants": ["bbk ", "mien tay restaurant"],
    "Friends/Family": ["faye connolly", "Grace Chadwick"],
    "Subscriptions": [
        "spotify",
        "conservative central",
        "The Labour Party",
        "rabblelondon",
    ],
    "Bills": [
        "barclays woolwich mortgages",
        "london borough of lamb",
        "thames water",
        "the gym group",
        "community fibre",
        "smarty",
        "octopus energy",
    ],
    "Online transactions": ["Tesco", "Ebay", "Amazon", "Paypal", "Amazon"],
    "Pubs": [
        " pub ",
        "minories london",
        "canova hall",
    ],  # needs to be the final entry because of some generally named pubs
}
known_vendors = {vendor_group: 0 for vendor_group in vendor_groups.keys()}
classify_pubs = True

if classify_pubs:
    not_pubs_list = ["amazon", "tesco"]
    with open("data/open_pubs.csv") as csv_file:
        csv_reader = csv.reader(csv_file, delimiter=",")
        for row in csv_reader:
            pub_name = row[1].lower()
            num_words = len(pub_name.split(" "))
            if num_words > 2:
                pub_name = pub_name.replace("the ", "")
            if pub_name not in not_pubs_list:
                vendor_groups["Pubs"].append(pub_name)

total_payments = Decimal(0)
month_quantity = 1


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


def draw_pie_chart(known_vendors: dict, total_payments: Decimal) -> None:

    # Creating dataset
    labels = [
        f"{vendor_group} (£{round(total, 2)})"
        for vendor_group, total in known_vendors.items()
        if total > 0
    ]

    data = [value for value in known_vendors.values() if value > 0]

    # Creating plot
    fig = plt.figure(figsize=(10, 7))  # specifies size of window
    plt.pie(data, labels=labels)
    plt.title(
        f"Spending from  {one_month_ago_datetime.strftime('%d-%m-%Y')} to {datetime.today().strftime('%d-%m-%Y')} (£{total_payments})"
    )

    # show plot
    plt.show()


class Transaction:

    def __init__(self, date: datetime, vendor: str, value: str):
        self._date = date
        self._vendor = " ".join(vendor.split())
        self._value = Decimal(value)

    def getDate(self):
        return self._date.date()

    def getVendor(self):
        return self._vendor

    def getValue(self):
        return self._value


def getTransactionFromTransactionRowStarling(row) -> Transaction:

    transaction_date = row[0].split("/")
    transaction_datetime = datetime(
        int(transaction_date[2]),
        int(transaction_date[1]),
        int(transaction_date[0]),
    )
    transaction_vendor = f"{row[1].lower()} - {row[2].lower()}"
    payment_value = Decimal(row[4]) * -1
    return Transaction(transaction_datetime, transaction_vendor, payment_value)


def getTransactionFromTransactionRowAmex(row: str) -> Transaction:
    transaction_date = row[0].split("/")
    transaction_datetime = datetime(
        int(transaction_date[2]),
        int(transaction_date[1]),
        int(transaction_date[0]),
    )
    transaction_vendor = row[1].lower()
    payment_value = row[2]
    return Transaction(transaction_datetime, transaction_vendor, payment_value)


transaction_count = 0
transaction_group_table = [
    ["Tx no", "Tx source", "Tx group", "Value", "Tx description"]
]

for transaction_file in transaction_files:

    earliest_transaction_date_from_file = None
    lateest_transaction_date_from_file = None
    transaction_table = [["Tx no", "Tx group", "Value", "Tx description"]]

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
                transaction: Transaction = getTransactionFromTransactionRowAmex(
                    row
                )

            one_month_ago_datetime = datetime.today() - relativedelta(
                months=month_quantity
            )
            known_vendor_found = False

            # if one_month_ago_datetime > transaction:
            #     continue  # only collect transactions in the last month

            if "payment received" in transaction.getVendor():
                continue  # skip over amex bill payments
            transaction_count += 1
            row_count += 1

            if row_count == 1:
                earliest_transaction_date_from_file = transaction.getDate()

            transaction_group_name = find_transaction_group_name(
                transaction_vendor=transaction.getVendor(),
                vendor_groups=vendor_groups,
            )
            known_vendors[transaction_group_name] += transaction.getValue()

            total_payments += transaction.getValue()
            transaction_table.append(
                [
                    row_count,
                    os.path.basename(transaction_file),
                    transaction_group_name,
                    transaction.getValue(),
                    transaction.getVendor(),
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
                    ]
                )

        latest_transaction_date_from_file = transaction.getDate()
        if print_transaction_table:
            print(
                tabulate(
                    transaction_table,
                    headers=table_headers,
                    tablefmt=table_tablefmt,
                )
            )
        print(
            f"Processed {row_count} transactions from {transaction_file} covering a period from {earliest_transaction_date_from_file} to {latest_transaction_date_from_file}"
        )

print(f"Processed a total of {transaction_count} transactions")

if print_categorised_transaction_summary:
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

if transaction_group_table_group:
    print(f"Transaction group table group={transaction_group_table_group}")

    print(
        tabulate(
            transaction_group_table,
            headers=table_headers,
            tablefmt=table_tablefmt,
        )
    )

# if we are doing transactions from multiple banks we assume one is a current account
# with a credit card payment and one is a credit card, therefore we remove the credit card
# to avoid duplicating transactions
if len(transaction_files) > 1:
    known_vendors = {
        key: val
        for key, val in known_vendors.items()
        if "Credit cards" not in key
    }
if show_pie_chart:
    draw_pie_chart(known_vendors=known_vendors, total_payments=total_payments)
