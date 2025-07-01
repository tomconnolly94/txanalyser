use rust_decimal::Decimal;
use std::cmp::Ordering;

#[derive(Clone, serde::Serialize, Debug)]
pub struct Transaction {
    pub date: String,
    pub description: String,
    pub value: Decimal,
}

impl Ord for Transaction {
    fn cmp(&self, other: &Self) -> Ordering {
        let mut date1_split = self.date.split("/");
        let date1_day = date1_split.next();
        let date1_month = date1_split.next();
        let date1_year = date1_split.next();

        let mut date2_split = other.date.split("/");
        let date2_day = date2_split.next();
        let date2_month = date2_split.next();
        let date2_year = date2_split.next();

        if date1_year > date2_year {
            return Ordering::Less;
        } else if date1_year < date2_year {
            return Ordering::Greater;
        }
        if date1_month > date2_month {
            return Ordering::Less;
        } else if date1_month < date2_month {
            return Ordering::Greater;
        }
        if date1_day > date2_day {
            return Ordering::Less;
        } else if date1_day < date2_day {
            return Ordering::Greater;
        }
        return Ordering::Equal;
    }
}

impl PartialOrd for Transaction {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Transaction {
    fn eq(&self, other: &Self) -> bool {
        return self.date == other.date;
    }
}

impl Eq for Transaction {}

/***** Unit tests *****/

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::dec;

    #[test]
    fn test_sort_transactions() {
        let mut transactions = vec![
            Transaction {
                date: String::from("01/01/2010"),
                description: String::from("fakedescription1"),
                value: dec!(1.5),
            },
            Transaction {
                date: String::from("20/01/2010"),
                description: String::from("fakedescription2"),
                value: dec!(1.5),
            },
            Transaction {
                date: String::from("01/01/2009"),
                description: String::from("fakedescription3"),
                value: dec!(1.5),
            },
            Transaction {
                date: String::from("12/01/2001"),
                description: String::from("fakedescription4"),
                value: dec!(1.5),
            },
            Transaction {
                date: String::from("01/01/2002"),
                description: String::from("fakedescription5"),
                value: dec!(1.5),
            },
            Transaction {
                date: String::from("08/06/2025"),
                description: String::from("fakedescription6"),
                value: dec!(1.5),
            },
            Transaction {
                date: String::from("28/06/2025"),
                description: String::from("fakedescription7"),
                value: dec!(1.5),
            },
        ];

        transactions.sort();

        assert_eq!("fakedescription7", transactions[0].description);
        assert_eq!("fakedescription6", transactions[1].description);
        assert_eq!("fakedescription2", transactions[2].description);
        assert_eq!("fakedescription1", transactions[3].description);
        assert_eq!("fakedescription3", transactions[4].description);
        assert_eq!("fakedescription5", transactions[5].description);
        assert_eq!("fakedescription4", transactions[6].description);
    }
}
