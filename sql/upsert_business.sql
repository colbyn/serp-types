-- sql/upsert_business.sql
INSERT INTO business_entities (
  place_id, display_name, full_address, description_short, description_long,
  phone_display, phone_uri, reviews_total, reviews_score, reviews_link,
  review_highlight, schedule_hours, website_link, website_domain,
  neighborhood_name, city_and_state, display_category_labels
) VALUES (
  $1,$2,$3,$4,$5,
  $6,$7,$8,$9,$10,
  $11,$12,$13,$14,
  $15,$16,$17
)
ON CONFLICT (place_id) DO UPDATE SET
  display_name             = EXCLUDED.display_name,
  full_address             = EXCLUDED.full_address,
  description_short        = EXCLUDED.description_short,
  description_long         = EXCLUDED.description_long,
  phone_display            = EXCLUDED.phone_display,
  phone_uri                = EXCLUDED.phone_uri,
  reviews_total            = EXCLUDED.reviews_total,
  reviews_score            = EXCLUDED.reviews_score,
  reviews_link             = EXCLUDED.reviews_link,
  review_highlight         = EXCLUDED.review_highlight,
  schedule_hours           = EXCLUDED.schedule_hours,
  website_link             = EXCLUDED.website_link,
  website_domain           = EXCLUDED.website_domain,
  neighborhood_name        = EXCLUDED.neighborhood_name,
  city_and_state           = EXCLUDED.city_and_state,
  display_category_labels  = (
    SELECT ARRAY(
      SELECT DISTINCT x
      FROM unnest(
        COALESCE(business_entities.display_category_labels, ARRAY[]::text[])
        || COALESCE(EXCLUDED.display_category_labels, ARRAY[]::text[])
      ) AS t(x)
      ORDER BY x
    )
  );
