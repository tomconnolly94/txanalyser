#!/usr/bin/python

from datetime import datetime
from decimal import Decimal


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
