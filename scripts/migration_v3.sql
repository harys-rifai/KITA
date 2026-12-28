-- migration_v3: align column types with what clients/forms actually send
-- battery_level & duration can be fractional (0-1 or decimal seconds)
-- view_admin_feature_popularity depends on duration_seconds -> drop & recreate
DROP VIEW IF EXISTS master.view_admin_feature_popularity;
ALTER TABLE user_data.user_locations    ALTER COLUMN battery_level TYPE double precision;
ALTER TABLE user_data.app_telemetry     ALTER COLUMN battery_level_at_event TYPE double precision;
ALTER TABLE user_data.app_telemetry     ALTER COLUMN duration_seconds TYPE double precision;
CREATE VIEW master.view_admin_feature_popularity AS
 SELECT event_name,
    event_category,
    count(id) AS total_times_used,
    COALESCE(avg(duration_seconds), 0)::numeric AS avg_usage_duration_sec
   FROM user_data.app_telemetry
  GROUP BY event_name, event_category
  ORDER BY (count(id)) DESC;
