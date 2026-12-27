# Golden datasets

Add small, synthetic, versioned fixtures with known expected properties. Each fixture needs a data dictionary, generation script, licence, expected result, and known limitations.

Initial fixture ideas:
1. `campaign_ab.csv`: two campaign groups with known denominators and planted difference.
2. `messy_inventory.csv`: duplicate IDs, inconsistent category labels, missing optional values.
3. `survey_groups.csv`: independent groups with ordinal and continuous outcomes.
4. `monthly_energy.csv`: monthly time series with a deliberate gap and trend.

Never use real customer, student, patient, or employee data as an unreviewed golden fixture.
