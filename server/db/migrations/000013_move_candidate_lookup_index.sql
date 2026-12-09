-- migrate:up
-- findMoveCandidate() matches a newly-discovered file to an existing image by
-- (source_id, file_size, rounded mtime, extension). Without an index the scan
-- reads every row for the source on each call, making large rescans O(n^2).
CREATE INDEX IF NOT EXISTS idx_images_move_candidates ON images(source_id, file_size);

-- migrate:down
DROP INDEX IF EXISTS idx_images_move_candidates;
