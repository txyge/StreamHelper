
CREATE TABLE IF NOT EXISTS bot_streams (
    session_id INTEGER PRIMARY KEY REFERENCES sessions, external_id TEXT UNIQUE
);
CREATE TABLE IF NOT EXISTS bot_people (
    session_id INTEGER NOT NULL REFERENCES sessions, user_id TEXT NOT NULL,
    name TEXT NOT NULL, moderator INTEGER NOT NULL,
    PRIMARY KEY (session_id, user_id)
);
CREATE TABLE IF NOT EXISTS bot_topics (
    session_id INTEGER NOT NULL REFERENCES sessions, occurred REAL NOT NULL,
    category TEXT NOT NULL, title TEXT NOT NULL,
    PRIMARY KEY (session_id, occurred, category, title)
);
CREATE TABLE IF NOT EXISTS bot_messages (id TEXT PRIMARY KEY);

CREATE TABLE IF NOT EXISTS session_donations (
    session_id INTEGER NOT NULL REFERENCES sessions,
    id TEXT NOT NULL, occurred REAL NOT NULL, name TEXT NOT NULL,
    amount TEXT NOT NULL, currency TEXT NOT NULL,
    PRIMARY KEY (session_id,id)
);
CREATE TABLE IF NOT EXISTS donation_sync (
    session_id INTEGER PRIMARY KEY REFERENCES sessions, fetched_at REAL NOT NULL
);

CREATE INDEX IF NOT EXISTS marks_session ON marks(session_id);
CREATE INDEX IF NOT EXISTS questions_session ON questions(session_id);
