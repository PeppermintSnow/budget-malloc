-- NOTE: All currencies are stored as the lowest denomination
--       (i.e., cents instead of dollars)

PRAGMA foreign_keys = ON;

-- START Items --
CREATE TABLE categories (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    created_at INTEGER DEFAULT (unixepoch('now'))
);

CREATE TABLE vendors (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    description TEXT,
    created_at INTEGER DEFAULT (unixepoch('now'))
);

CREATE TABLE locations (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    is_online INTEGER DEFAULT 0 CHECK (is_online IN (0, 1)),
    parent_id INTEGER,
    created_at INTEGER DEFAULT (unixepoch('now')),
    
    FOREIGN KEY (parent_id) REFERENCES locations(id)
);

CREATE TABLE items (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    vendor_id INTEGER NOT NULL,
    price INTEGER NOT NULL CHECK (price >= 0),
    allow_multiple INTEGER DEFAULT 1 CHECK (allow_multiple IN (0, 1)),
    created_at INTEGER DEFAULT (unixepoch('now')),

    FOREIGN KEY (vendor_id) REFERENCES vendors(id)
);

CREATE INDEX idx_items_vendor ON items(vendor_id);

-- END Items --

-- START Buffers --
CREATE TABLE payment_sources (
    id INTEGER PRIMARY KEY, 
    name TEXT NOT NULL UNIQUE,
    total_amount INTEGER NOT NULL CHECK (total_amount >= 0),
    created_at INTEGER DEFAULT (unixepoch('now'))
);

CREATE TABLE buffers (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    starts_at INTEGER DEFAULT (unixepoch('now')),
    expires_at INTEGER NOT NULL,
    created_at INTEGER DEFAULT (unixepoch('now'))
);

CREATE TABLE buffer_funds (
    buffer_id INTEGER NOT NULL,
    payment_source_id INTEGER NOT NULL,
    allocated_amount INTEGER DEFAULT 0 CHECK (allocated_amount >= 0),

    PRIMARY KEY (buffer_id, payment_source_id),

    FOREIGN KEY (buffer_id) REFERENCES buffers(id),
    FOREIGN KEY (payment_source_id) REFERENCES payment_sources(id)
);

CREATE INDEX buffer_funds_buffer ON buffer_funds(buffer_id);

CREATE TABLE buffer_categories (
    buffer_id INTEGER NOT NULL,
    category_id INTEGER NOT NULL,

    PRIMARY KEY (buffer_id, category_id),

    FOREIGN KEY (buffer_id) REFERENCES buffers(id),
    FOREIGN KEY (category_id) REFERENCES categories(id)
);
-- END Buffers --

-- START Transactions --
CREATE TABLE transactions (
    id INTEGER PRIMARY KEY,
    payment_source_id INTEGER NOT NULL,
    name TEXT NOT NULL,
    location_id INTEGER NOT NULL,
    transaction_at INTEGER DEFAULT (unixepoch('now')),
    description TEXT,
    created_at INTEGER DEFAULT (unixepoch('now')),

    FOREIGN KEY (payment_source_id) REFERENCES payment_sources(id),
    FOREIGN KEY (location_id) REFERENCES locations(id)
);

CREATE INDEX idx_transactions_date ON transactions(transaction_at);
CREATE INDEX idx_transactions_payment_source ON transactions(payment_source_id);

CREATE TABLE transaction_details (
    id INTEGER PRIMARY KEY,
    transaction_id INTEGER NOT NULL,
    item_id INTEGER NOT NULL,
    unit_price INTEGER NOT NULL CHECK (unit_price >= 0), -- Price snapshot of item
    quantity INTEGER DEFAULT 1 CHECK (quantity >= 1),
    subtotal INTEGER GENERATED ALWAYS AS (unit_price * quantity) STORED,

    FOREIGN KEY (transaction_id) REFERENCES transactions(id) ON DELETE CASCADE,
    FOREIGN KEY (item_id) REFERENCES items(id)
);

CREATE INDEX idx_transaction_details_transaction ON transaction_details(transaction_id);
CREATE INDEX idx_transaction_details_item ON transaction_details(item_id);

CREATE TABLE transaction_detail_categories (
    transaction_detail_id INTEGER NOT NULL,
    category_id INTEGER NOT NULL,

    PRIMARY KEY (transaction_detail_id, category_id),

    FOREIGN KEY (transaction_detail_id) REFERENCES transaction_details(id) ON DELETE CASCADE,
    FOREIGN KEY (category_id) REFERENCES categories(id)
);

CREATE INDEX idx_transaction_detail_categories_category ON transaction_detail_categories(category_id);
-- END Transactions --

-- Seeders
-- Categories
INSERT INTO categories (id, name)
VALUES
    (1, 'Food'),
    (2, 'Transportation'),
    (3, 'Utilities'),
    (4, 'Entertainment');

-- Vendors
INSERT INTO vendors (id, name, description)
VALUES
    (1, 'Jollibee', 'Fast food chain'),
    (2, 'Shell', 'Fuel station'),
    (3, 'Meralco', 'Electric utility'),
    (4, 'Steam', 'Digital game platform');

-- Locations
INSERT INTO locations (id, name, is_online, parent_id)
VALUES
    (1, 'Quezon City', 0, NULL),
    (2, 'SM North EDSA', 0, 1),
    (3, 'Online', 1, NULL);

-- Payment Sources
INSERT INTO payment_sources (id, name, total_amount)
VALUES
    (1, 'Cash Wallet', 500000),
    (2, 'BPI Savings', 2500000);

-- Items
INSERT INTO items (
    id,
    name,
    vendor_id,
    price,
    allow_multiple
)
VALUES
    (1, 'Burger Steak', 1, 8500, 1),
    (2, 'French Fries', 1, 5500, 1),
    (3, 'Gasoline', 2, 6500, 1),
    (4, 'Electric Bill', 3, 120000, 0),
    (5, 'Balatro', 4, 59900, 0);

-- Buffers
INSERT INTO buffers (
    id,
    name,
    starts_at,
    expires_at
)
VALUES
    (
        1,
        'July Food Budget',
        unixepoch('2026-06-01'),
        unixepoch('2026-06-31')
    );

-- Buffer Funds
INSERT INTO buffer_funds (
    buffer_id,
    payment_source_id,
    allocated_amount
)
VALUES
    (1, 2, 300000);

-- Buffer Categories
INSERT INTO buffer_categories (
    buffer_id,
    category_id
)
VALUES
    (1, 1);

-- Transaction
INSERT INTO transactions (
    id,
    payment_source_id,
    name,
    location_id,
    transaction_at,
    description
)
VALUES
    (
        1,
        2,
        'Lunch at Jollibee',
        2,
        unixepoch('2026-06-15 12:30:00'),
        'Lunch with coworkers'
    );

-- Transaction Details
INSERT INTO transaction_details (
    id,
    transaction_id,
    item_id,
    unit_price,
    quantity
)
VALUES
    (
        1,
        1,
        1,
        8500,
        2
    ),
    (
        2,
        1,
        2,
        5500,
        1
    );

-- Detail Categories
INSERT INTO transaction_detail_categories (
    transaction_detail_id,
    category_id
)
VALUES
    (1, 1),
    (2, 1);

-- Another Transaction
INSERT INTO transactions (
    id,
    payment_source_id,
    name,
    location_id,
    transaction_at,
    description
)
VALUES
    (
        2,
        1,
        'Gas Refill',
        1,
        unixepoch('2026-06-16 09:00:00'),
        'Weekly fuel'
    );

INSERT INTO transaction_details (
    id,
    transaction_id,
    item_id,
    unit_price,
    quantity
)
VALUES
    (
        3,
        2,
        3,
        6500,
        10
    );

INSERT INTO transaction_detail_categories (
    transaction_detail_id,
    category_id
)
VALUES
    (3, 2);

-- Online Purchase
INSERT INTO transactions (
    id,
    payment_source_id,
    name,
    location_id,
    transaction_at,
    description
)
VALUES
    (
        3,
        2,
        'Steam Purchase',
        3,
        unixepoch('2026-06-18 20:15:00'),
        'Bought Balatro'
    );

INSERT INTO transaction_details (
    id,
    transaction_id,
    item_id,
    unit_price,
    quantity
)
VALUES
    (
        4,
        3,
        5,
        59900,
        1
    );

INSERT INTO transaction_detail_categories (
    transaction_detail_id,
    category_id
)
VALUES
    (4, 4);
