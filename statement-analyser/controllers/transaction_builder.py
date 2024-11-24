#!/usr/bin/python

# external imports
from datetime import datetime
from decimal import Decimal

# internal imports
from data_types.transaction import Transaction


# produce Transaction from a starling bank transaction record row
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


# produce Transaction from a american express transaction record row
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
