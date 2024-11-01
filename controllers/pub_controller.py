#!/usr/bin/python

# external imports
import csv


def get_pub_names():
    valid_pubs = []
    not_pubs_list = [
        "amazon",
        "tesco",
    ]  # used to exclude pubs that will confuse classification
    with open("data/open_pubs.csv") as csv_file:
        csv_reader = csv.reader(csv_file, delimiter=",")
        for row in csv_reader:
            pub_name = row[1].lower()
            num_words = len(pub_name.split(" "))
            if num_words > 2:
                pub_name = pub_name.replace("the ", "")
            if pub_name not in not_pubs_list:
                valid_pubs.append(pub_name)
    return valid_pubs
