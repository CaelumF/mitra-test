CREATE TABLE ad (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES user_account(id) ON DELETE CASCADE,
    search_terms TEXT NOT NULL,
    qualifying_instructions TEXT NOT NULL,
    outreach_instructions TEXT,
    auto_send BOOLEAN NOT NULL DEFAULT FALSE,
    status SMALLINT NOT NULL DEFAULT 1, -- 1: draft, 2: launched, 3: stopped
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_ad_user_id ON ad(user_id);
