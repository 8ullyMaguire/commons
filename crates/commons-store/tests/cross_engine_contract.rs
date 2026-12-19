//! Row 69 — the cross-engine contract as one test: the same object through
//! SQLite and through Postgres, and the two stored rows compared column by column.
//!
//! §3.5 makes "one behaviour across both engines" a property of the product, so
//! this test creates ONE draft through the same `create` call on each engine,
//! asserts the derived id agrees, and then reads both rows back with the same
//! SQL and asserts they are equal in every column a caller can read.
//!
//! `created_at` / `updated_at` are deliberately not in the compared set: they
//! are wall clock, so they differ between two creates on any engine and their
//! equality would be a test that fails for the wrong reason. Their shape
//! (non-empty) is asserted instead.
//!
//! DATABASE_URL unset is a loud failure, not a skip — a parity test that skips
//! when the second engine is absent is a parity test that never runs (see
//! tests/harness/mod.rs).

#[path = "harness/mod.rs"]
mod harness;
use harness::{postgres_store, sqlite_store};

use commons_store::create::{create, ObjectDraft};
use commons_store::db::Store;
use commons_store::filter_ast::CallerId;

/// The columns a caller can read off an object, in schema order, timestamps excluded.
type ObjectRow = (
    String,         // id
    String,         // kind
    Option<String>, // title
    Option<String>, // description
    Option<String>, // date
    Option<String>, // producer_id
    String,         // organized
    i64,            // rating_sum
    i64,            // rating_count
);

const OBJECT_SQL: &str = "SELECT id, kind, title, description, date, producer_id, organized, \
                          rating_sum, rating_count FROM object WHERE id = ?";

async fn object_row(store: &Store, id: &str) -> ObjectRow {
    match store {
        Store::Sqlite(pool) => sqlx::query_as::<_, ObjectRow>(OBJECT_SQL)
            .bind(id)
            .fetch_one(pool)
            .await
            .unwrap_or_else(|e| panic!("sqlite: object {id}: {e}")),
        Store::Postgres(pool) => {
            let bound = Store::bind_sql(OBJECT_SQL);
            sqlx::query_as::<_, ObjectRow>(&bound)
                .bind(id)
                .fetch_one(pool)
                .await
                .unwrap_or_else(|e| panic!("postgres: object {id}: {e}"))
        }
    }
}

async fn stamps_present(store: &Store, id: &str) -> () {
    let sql = "SELECT created_at, updated_at FROM object WHERE id = ?";
    let pair: (String, String) = match store {
        Store::Sqlite(pool) => sqlx::query_as::<_, (String, String)>(sql)
            .bind(id)
            .fetch_one(pool)
            .await
            .unwrap(),
        Store::Postgres(pool) => {
            let bound = Store::bind_sql(sql);
            sqlx::query_as::<_, (String, String)>(&bound)
                .bind(id)
                .fetch_one(pool)
                .await
                .unwrap()
        }
    };
    assert!(
        !pair.0.is_empty(),
        "created_at is written on {}/{}",
        store_name(store),
        id
    );
    assert!(
        !pair.1.is_empty(),
        "updated_at is written on {}/{}",
        store_name(store),
        id
    );
}

fn store_name(store: &Store) -> &'static str {
    match store {
        Store::Sqlite(_) => "sqlite",
        Store::Postgres(_) => "postgres",
    }
}

#[tokio::test]
async fn the_same_object_through_sqlite_and_postgres_is_one_row() {
    let sqlite = sqlite_store().await;
    let postgres = postgres_store().await;

    let stamp = uuid::Uuid::new_v4().simple().to_string();
    let draft = ObjectDraft {
        description: Some(format!("contract {stamp}")),
        ..ObjectDraft::new("scene").title(format!("cross-engine-contract-{stamp}"))
    };
    let owner = CallerId {
        account_id: Some(format!("acct-{stamp}")),
        ..CallerId::anonymous()
    };

    let sqlite_id = create(&sqlite, &draft, &owner).await.unwrap();
    let postgres_id = create(&postgres, &draft, &owner).await.unwrap();
    assert_eq!(
        sqlite_id, postgres_id,
        "the derived id is a pure function of the draft, so both engines must derive it"
    );

    let from_sqlite = object_row(&sqlite, &sqlite_id).await;
    let from_postgres = object_row(&postgres, &postgres_id).await;
    assert_eq!(
        from_sqlite, from_postgres,
        "the same object on the two engines must read back as the same row"
    );

    assert_eq!(
        from_sqlite.0, sqlite_id,
        "the row is the one create returned"
    );
    assert_eq!(from_sqlite.1, "scene");
    assert_eq!(
        from_sqlite.6, "unreviewed",
        "the schema default for organized agrees across engines"
    );
    assert_eq!(
        (from_sqlite.7, from_sqlite.8),
        (0, 0),
        "rating columns start at zero on both"
    );

    stamps_present(&sqlite, &sqlite_id).await;
    stamps_present(&postgres, &postgres_id).await;
}
