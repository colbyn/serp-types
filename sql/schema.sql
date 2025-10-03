-- sql/schema.sql
CREATE TABLE IF NOT EXISTS business_entities (
  place_id                 text PRIMARY KEY,
  display_name             text,
  full_address             text,
  description_short        text,
  description_long         text,
  phone_display            text,
  phone_uri                text,
  reviews_total            bigint,
  reviews_score            double precision CHECK (reviews_score BETWEEN 0 AND 5),
  reviews_link             text,
  review_highlight         text,
  schedule_hours           jsonb,
  website_link             text,
  website_domain           text,
  neighborhood_name        text,
  city_and_state           text,
  display_category_labels  text[]
);

CREATE INDEX IF NOT EXISTS idx_business_entities_domain ON business_entities (website_domain);
CREATE INDEX IF NOT EXISTS idx_business_entities_display_cat ON business_entities USING gin (display_category_labels);
CREATE INDEX IF NOT EXISTS idx_business_entities_hours_gin ON business_entities USING gin (schedule_hours);
