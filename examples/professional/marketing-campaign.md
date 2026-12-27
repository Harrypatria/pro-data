# Example: campaign comparison

## User request
"Did Campaign B perform better than Campaign A?"

## Frame
senior-data asks what "better" means: conversion rate, revenue per eligible visitor, acquisition cost, or another outcome. It confirms the denominator, time window, eligibility, and whether allocation was randomised.

## Data
Synthetic CSV fields: campaign_id, eligible_visitors, conversions, spend, revenue, date.

## Workflow
Ingest -> Profile -> Explore -> Method -> Test (if design supports inference) -> Review -> Verify -> Decide -> Deliver.

## Important limitation
If campaign allocation was not randomised, observed differences may reflect audience or channel differences. A two-proportion test alone does not establish causal campaign lift.
