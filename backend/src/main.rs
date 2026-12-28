use axum::{routing::get, Router, Json};
use axum::response::Html;
use sqlx::postgres::PgPoolOptions;
use std::net::SocketAddr;
use std::sync::Arc;

#[derive(Clone)]
struct AppState { pool: sqlx::PgPool }

fn bd(o: Option<rust_decimal::Decimal>) -> String { o.map(|d| d.to_string()).unwrap_or_else(|| "0".into()) }

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    dotenvy::dotenv().ok();
    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "postgres://postgres:Password09!@localhost:5006/db_assitant".into());
    let pool = PgPoolOptions::new().max_connections(5).connect(&db_url).await.unwrap();
    let state = Arc::new(AppState { pool });

    let app = Router::new()
        .route("/", get(|| async { Html(include_str!("../static/index.html")) }))
        .route("/health", get(|| async { "ok" }))
        .route("/api/login", axum::routing::post(login))
        .route("/api/users", get(list_users))
        .route("/api/profiles", get(list_profiles))
        .route("/api/billing", get(list_billing))
        .route("/api/devices", get(list_devices))
        .route("/api/login_history", get(list_login))
        .route("/api/transactions", get(list_tx))
        .route("/api/medications", get(list_meds))
        .route("/api/medication_logs", get(list_med_logs))
        .route("/api/schedules", get(list_sched))
        .route("/api/locations", get(list_loc))
        .route("/api/safe_zones", get(list_safe_zones))
        .route("/api/reminders", get(list_reminders))
        .route("/api/todo_tasks", get(list_todo))
        .route("/api/sync_status", get(list_sync))
        .route("/api/telemetry", get(list_telemetry))
        .route("/api/report/finance", get(report_finance))
        .route("/api/report/medication", get(report_med))
        .route("/api/report/child", get(report_child))
        .route("/api/report/mrr", get(report_mrr))
        .route("/api/report/system_health", get(report_system_health))
        .route("/api/report/feature_popularity", get(report_feature_popularity))
        .route("/api/register", axum::routing::post(register))
        .route("/api/sync/push", axum::routing::post(sync_push))
        .route("/api/sync/pull", get(sync_pull))
        .route("/api/alerts", get(alerts))
        .route("/api/ocr/parse", axum::routing::post(ocr_parse))
        .route("/api/profile/pin", axum::routing::post(verify_pin))
        .route("/api/sos", axum::routing::post(sos))
        .route("/api/scam/check", axum::routing::post(scam_check))
        .route("/api/bills/detect", get(bills_detect))
        .route("/api/export/finance", get(export_finance))
        .route("/api/summary/child", get(child_summary))
        .route("/api/usage", get(usage))
        .route("/api/upload", axum::routing::post(upload))
        .route("/uploads/:file", get(serve_upload))
        .route("/api/apps_versions", get(list_apps_ver))
        .route("/api/backend_versions", get(list_backend_ver))
        .route("/api/config", get(list_config))
        .route("/api/notify_issue", get(list_notify))
        .route("/api/crud/:table", axum::routing::get(crud_list).post(crud_create).put(crud_update_all))
        .route("/api/crud/:table/:id", axum::routing::get(crud_get).put(crud_update_one).delete(crud_delete_one))
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    tracing::info!("listening on {}", addr);
    let listener = match tokio::net::TcpListener::bind(addr).await {
        Ok(l) => l,
        Err(e) => {
            tracing::error!("failed to bind {}: {} (is another instance already running?)", addr, e);
            std::process::exit(1);
        }
    };
    axum::serve(listener, app).await.unwrap();
}

async fn list_users(axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let rows = sqlx::query!("SELECT id, email, subscription_status FROM master.users").fetch_all(&s.pool).await.unwrap();
    let v: Vec<_> = rows.iter().map(|r| serde_json::json!({"id":r.id,"email":r.email,"status":r.subscription_status})).collect();
    Json(serde_json::json!(v))
}
async fn login(axum::extract::State(s): axum::extract::State<Arc<AppState>>, axum::extract::Json(body): axum::extract::Json<serde_json::Value>) -> Json<serde_json::Value> {
    let email = body.get("email").and_then(|v| v.as_str()).unwrap_or("");
    let pass = body.get("password").and_then(|v| v.as_str()).unwrap_or("");
    let row = sqlx::query!("SELECT id, password_hash FROM master.users WHERE email=$1", email).fetch_optional(&s.pool).await.unwrap();
    match row {
        Some(r) => {
            let ok = bcrypt::verify(pass, &r.password_hash).unwrap_or(false);
            if ok { Json(serde_json::json!({"ok":true,"token":"demo","user_id":r.id})) } else { Json(serde_json::json!({"ok":false,"error":"invalid password"})) }
        }
        None => Json(serde_json::json!({"ok":false,"error":"user not found"})),
    }
}

async fn list_profiles(axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let rows = sqlx::query!("SELECT id, user_id, profile_name, age_group FROM master.user_profiles").fetch_all(&s.pool).await.unwrap();
    let v: Vec<_> = rows.iter().map(|r| serde_json::json!({"id":r.id,"user_id":r.user_id,"name":r.profile_name,"age_group":r.age_group})).collect();
    Json(serde_json::json!(v))
}
async fn list_billing(axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let rows = sqlx::query!("SELECT id, user_id, amount, payment_method, payment_status FROM master.billing_history").fetch_all(&s.pool).await.unwrap();
    let v: Vec<_> = rows.iter().map(|r| serde_json::json!({"id":r.id,"user_id":r.user_id,"amount":r.amount.map(|d| d.to_string()).unwrap_or_default(),"method":r.payment_method,"status":r.payment_status})).collect();
    Json(serde_json::json!(v))
}
async fn list_devices(axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let rows = sqlx::query!("SELECT id, user_id, device_name, os_platform, is_trusted FROM master.user_devices").fetch_all(&s.pool).await.unwrap();
    let v: Vec<_> = rows.iter().map(|r| serde_json::json!({"id":r.id,"user_id":r.user_id,"name":r.device_name,"os":r.os_platform,"trusted":r.is_trusted})).collect();
    Json(serde_json::json!(v))
}
async fn list_login(axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let rows = sqlx::query!("SELECT id, user_id, ip_address, connection_type, status FROM master.login_history").fetch_all(&s.pool).await.unwrap();
    let v: Vec<_> = rows.iter().map(|r| serde_json::json!({"id":r.id,"user_id":r.user_id,"ip":r.ip_address,"conn":r.connection_type,"status":r.status})).collect();
    Json(serde_json::json!(v))
}
async fn list_tx(axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let rows = sqlx::query!("SELECT id, transaction_type, amount, merchant_name, transaction_date FROM user_data.transactions ORDER BY transaction_date DESC LIMIT 200").fetch_all(&s.pool).await.unwrap();
    let v: Vec<_> = rows.iter().map(|r| serde_json::json!({"id":r.id,"type":r.transaction_type,"amount":bd(Some(r.amount)),"merchant":r.merchant_name,"date":r.transaction_date.to_string()})).collect();
    Json(serde_json::json!(v))
}
async fn list_meds(axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let rows = sqlx::query!("SELECT id, medication_name, remaining_stock FROM user_data.medications").fetch_all(&s.pool).await.unwrap();
    let v: Vec<_> = rows.iter().map(|r| serde_json::json!({"id":r.id,"name":r.medication_name,"stock":r.remaining_stock})).collect();
    Json(serde_json::json!(v))
}
async fn list_med_logs(axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let rows = sqlx::query!("SELECT id, medication_id, status, scheduled_time FROM user_data.medication_logs").fetch_all(&s.pool).await.unwrap();
    let v: Vec<_> = rows.iter().map(|r| serde_json::json!({"id":r.id,"med_id":r.medication_id,"status":r.status,"scheduled":r.scheduled_time.to_string()})).collect();
    Json(serde_json::json!(v))
}
async fn list_sched(axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let rows = sqlx::query!("SELECT id, day_of_week, activity_name, is_completed FROM user_data.child_schedules").fetch_all(&s.pool).await.unwrap();
    let v: Vec<_> = rows.iter().map(|r| serde_json::json!({"id":r.id,"day":r.day_of_week,"activity":r.activity_name,"done":r.is_completed})).collect();
    Json(serde_json::json!(v))
}
async fn list_loc(axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let rows = sqlx::query!("SELECT id, latitude, longitude, battery_level FROM user_data.user_locations ORDER BY captured_at DESC LIMIT 200").fetch_all(&s.pool).await.unwrap();
    let v: Vec<_> = rows.iter().map(|r| serde_json::json!({"id":r.id,"lat":r.latitude,"lon":r.longitude,"battery":r.battery_level})).collect();
    Json(serde_json::json!(v))
}
async fn list_safe_zones(axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let rows = sqlx::query!("SELECT id, zone_name, radius_meters FROM user_data.safe_zones").fetch_all(&s.pool).await.unwrap();
    let v: Vec<_> = rows.iter().map(|r| serde_json::json!({"id":r.id,"zone":r.zone_name,"radius":r.radius_meters})).collect();
    Json(serde_json::json!(v))
}
async fn list_reminders(axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let rows = sqlx::query!("SELECT id, title, reminder_time, is_active FROM user_data.reminders").fetch_all(&s.pool).await.unwrap();
    let v: Vec<_> = rows.iter().map(|r| serde_json::json!({"id":r.id,"title":r.title,"time":r.reminder_time.to_string(),"active":r.is_active})).collect();
    Json(serde_json::json!(v))
}
async fn list_todo(axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let rows = sqlx::query!("SELECT id, task_title, category, priority, is_completed FROM user_data.todo_tasks").fetch_all(&s.pool).await.unwrap();
    let v: Vec<_> = rows.iter().map(|r| serde_json::json!({"id":r.id,"title":r.task_title,"category":r.category,"priority":r.priority,"done":r.is_completed})).collect();
    Json(serde_json::json!(v))
}
async fn list_sync(axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let rows = sqlx::query!("SELECT id, user_id, records_synced_count, last_connection_type FROM user_data.sync_status").fetch_all(&s.pool).await.unwrap();
    let v: Vec<_> = rows.iter().map(|r| serde_json::json!({"id":r.id,"user_id":r.user_id,"records":r.records_synced_count,"conn":r.last_connection_type})).collect();
    Json(serde_json::json!(v))
}
async fn list_telemetry(axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let rows = sqlx::query!("SELECT id, event_name, event_category, duration_seconds FROM user_data.app_telemetry").fetch_all(&s.pool).await.unwrap();
    let v: Vec<_> = rows.iter().map(|r| serde_json::json!({"id":r.id,"event":r.event_name,"category":r.event_category,"duration":r.duration_seconds})).collect();
    Json(serde_json::json!(v))
}
async fn report_finance(axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let rows = sqlx::query!("SELECT user_id, report_month, total_income, total_expense, net_balance FROM user_data.view_monthly_finance_report").fetch_all(&s.pool).await.unwrap();
    let v: Vec<_> = rows.iter().map(|r| serde_json::json!({"user":r.user_id,"month":r.report_month,"income":bd(r.total_income),"expense":bd(r.total_expense),"net":bd(r.net_balance)})).collect();
    Json(serde_json::json!(v))
}
async fn report_med(axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let rows = sqlx::query!("SELECT profile_name, total_scheduled, total_taken, compliance_percentage FROM user_data.view_senior_medication_compliance").fetch_all(&s.pool).await.unwrap();
    let v: Vec<_> = rows.iter().map(|r| serde_json::json!({"profile":r.profile_name,"scheduled":r.total_scheduled,"taken":r.total_taken,"pct":bd(r.compliance_percentage)})).collect();
    Json(serde_json::json!(v))
}
async fn report_child(axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let rows = sqlx::query!("SELECT profile_name, total_tasks, completed_tasks, total_points_earned FROM user_data.view_child_activity_score").fetch_all(&s.pool).await.unwrap();
    let v: Vec<_> = rows.iter().map(|r| serde_json::json!({"profile":r.profile_name,"tasks":r.total_tasks,"done":r.completed_tasks,"points":r.total_points_earned.map(|d| d.to_string()).unwrap_or_else(|| "0".into())})).collect();
    Json(serde_json::json!(v))
}
async fn report_mrr(axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let rows = sqlx::query!("SELECT billing_month, total_subscribers, total_revenue_idr, payment_method FROM master.view_admin_mrr_report").fetch_all(&s.pool).await.unwrap();
    let v: Vec<_> = rows.iter().map(|r| serde_json::json!({"month":r.billing_month,"subs":r.total_subscribers,"revenue":bd(r.total_revenue_idr),"method":r.payment_method})).collect();
    Json(serde_json::json!(v))
}
async fn list_apps_ver(axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let rows = sqlx::query!("SELECT id, version, release_date, features, status FROM master.apps_versions ORDER BY id DESC").fetch_all(&s.pool).await.unwrap();
    let v: Vec<_> = rows.iter().map(|r| serde_json::json!({"id":r.id,"version":r.version,"date":r.release_date.map(|d| d.to_string()).unwrap_or_default(),"features":r.features,"status":r.status})).collect();
    Json(serde_json::json!(v))
}
async fn list_backend_ver(axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let rows = sqlx::query!("SELECT id, version, release_date, features, status FROM master.backend_versions ORDER BY id DESC").fetch_all(&s.pool).await.unwrap();
    let v: Vec<_> = rows.iter().map(|r| serde_json::json!({"id":r.id,"version":r.version,"date":r.release_date.map(|d| d.to_string()).unwrap_or_default(),"features":r.features,"status":r.status})).collect();
    Json(serde_json::json!(v))
}
async fn list_notify(axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let rows = sqlx::query!("SELECT id, title, message, level, is_read FROM master.notify_issue ORDER BY id DESC").fetch_all(&s.pool).await.unwrap();
    let v: Vec<_> = rows.iter().map(|r| serde_json::json!({"id":r.id,"title":r.title,"message":r.message,"level":r.level,"read":r.is_read})).collect();
    Json(serde_json::json!(v))
}

async fn list_config(axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let rows = sqlx::query!("SELECT id, config_key, config_value FROM master.app_config").fetch_all(&s.pool).await.unwrap();
    let v: Vec<_> = rows.iter().map(|r| serde_json::json!({"id":r.id,"key":r.config_key,"value":r.config_value.to_string()})).collect();
    Json(serde_json::json!(v))
}

async fn crud_delete_one(axum::extract::Path((table,id)): axum::extract::Path<(String,i64)>, axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let qn = match table_name(&table) { Some(v)=>v, None=>return Json(serde_json::json!({"ok":false,"error":"unknown table"})) };
    let q=format!("DELETE FROM {} WHERE id=$1", qn);
    let r=sqlx::query(&q).bind(id).execute(&s.pool).await;
    match r { Ok(_) => Json(serde_json::json!({"ok":true})), Err(e) => Json(serde_json::json!({"ok":false,"error":e.to_string()})) }
}


fn table_name(t: &str) -> Option<&'static str> {
    match t {
        "users" => Some("master.users"),
        "user_profiles" => Some("master.user_profiles"),
        "billing_history" => Some("master.billing_history"),
        "user_devices" => Some("master.user_devices"),
        "login_history" => Some("master.login_history"),
        "transactions" => Some("user_data.transactions"),
        "medications" => Some("user_data.medications"),
        "medication_logs" => Some("user_data.medication_logs"),
        "child_schedules" => Some("user_data.child_schedules"),
        "user_locations" => Some("user_data.user_locations"),
        "safe_zones" => Some("user_data.safe_zones"),
        "reminders" => Some("user_data.reminders"),
        "todo_tasks" => Some("user_data.todo_tasks"),
        "sync_status" => Some("user_data.sync_status"),
        "app_telemetry" => Some("user_data.app_telemetry"),
        "config" => Some("master.app_config"),
        "notify_issue" => Some("master.notify_issue"),
        "apps_versions" => Some("master.apps_versions"),
        "backend_versions" => Some("master.backend_versions"),
        _ => None,
    }
}

async fn crud_list(axum::extract::Path(table): axum::extract::Path<String>, axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let qn = match table_name(&table) { Some(v)=>v, None=>return Json(serde_json::json!({"ok":false,"error":"unknown table"})) };
    let q = format!("SELECT row_to_json(t) FROM {} t", qn);
    let rows: Vec<(serde_json::Value,)> = sqlx::query_as(&q).fetch_all(&s.pool).await.unwrap_or_default();
    let v: Vec<_> = rows.into_iter().map(|r| r.0).collect();
    Json(serde_json::json!(v))
}
async fn crud_get(axum::extract::Path((table,id)): axum::extract::Path<(String,String)>, axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let qn = match table_name(&table) { Some(v)=>v, None=>return Json(serde_json::json!({"ok":false,"error":"unknown table"})) };
    let q = format!("SELECT row_to_json(t) FROM {} t WHERE t.id::text=$1", qn);
    let row: Option<(serde_json::Value,)> = sqlx::query_as(&q).bind(id).fetch_optional(&s.pool).await.unwrap_or(None);
    Json(serde_json::json!(row.map(|r| r.0)))
}
async fn crud_create(axum::extract::Path(table): axum::extract::Path<String>, axum::extract::State(s): axum::extract::State<Arc<AppState>>, axum::extract::Json(body): axum::extract::Json<serde_json::Value>) -> Json<serde_json::Value> {
    let qn = match table_name(&table) { Some(v)=>v, None=>return Json(serde_json::json!({"ok":false,"error":"unknown table"})) };
    let obj = body.as_object().cloned().unwrap_or_default();
    if obj.is_empty() { return Json(serde_json::json!({"ok":false,"error":"empty body"})); }
    let cols: Vec<&String> = obj.keys().collect();
    let placeholders: Vec<String> = (1..=cols.len()).map(|i| format!("${}", i)).collect();
    // simpler: just insert and return ok
    let q = format!("INSERT INTO {} ({}) VALUES ({})", qn, cols.iter().map(|c| format!("\"{}\"", c)).collect::<Vec<_>>().join(","), placeholders.join(","));
    let mut query = sqlx::query(&q);
    for c in &cols {
        let v = &obj[*c];
        if v.is_null() { query = query.bind(None::<String>); }
        else if let Some(n)=v.as_i64() { query = query.bind(n); }
        else if let Some(n)=v.as_f64() { query = query.bind(n); }
        else if let Some(b)=v.as_bool() { query = query.bind(b); }
        else { query = query.bind(v.to_string().trim_matches('"').to_string()); }
    }
    match query.execute(&s.pool).await { Ok(_) => Json(serde_json::json!({"ok":true})), Err(e)=>Json(serde_json::json!({"ok":false,"error":e.to_string()})) }
}
async fn crud_update_one(axum::extract::Path((table,id)): axum::extract::Path<(String,String)>, axum::extract::State(s): axum::extract::State<Arc<AppState>>, axum::extract::Json(body): axum::extract::Json<serde_json::Value>) -> Json<serde_json::Value> {
    let qn = match table_name(&table) { Some(v)=>v, None=>return Json(serde_json::json!({"ok":false,"error":"unknown table"})) };
    let obj = body.as_object().cloned().unwrap_or_default();
    if obj.is_empty() { return Json(serde_json::json!({"ok":false,"error":"empty body"})); }
    let cols: Vec<&String> = obj.keys().collect();
    let sets: Vec<String> = cols.iter().enumerate().map(|(i,c)| format!("\"{}\"=${}", c, i+1)).collect();
    let q = format!("UPDATE {} SET {} WHERE id::text=${}", qn, sets.join(","), cols.len()+1);
    let mut query = sqlx::query(&q);
    for c in &cols {
        let v = &obj[*c];
        if v.is_null() { query = query.bind(None::<String>); }
        else if let Some(n)=v.as_i64() { query = query.bind(n); }
        else if let Some(n)=v.as_f64() { query = query.bind(n); }
        else if let Some(b)=v.as_bool() { query = query.bind(b); }
        else { query = query.bind(v.to_string().trim_matches('"').to_string()); }
    }
    query = query.bind(id);
    match query.execute(&s.pool).await { Ok(_) => Json(serde_json::json!({"ok":true})), Err(e)=>Json(serde_json::json!({"ok":false,"error":e.to_string()})) }
}
async fn crud_update_all(axum::extract::Path(_table): axum::extract::Path<String>, axum::extract::State(_s): axum::extract::State<Arc<AppState>>, axum::extract::Json(_body): axum::extract::Json<serde_json::Value>) -> Json<serde_json::Value> {
    Json(serde_json::json!({"ok":false,"error":"use /:id"}))
}

// ===================== FEATURE ENDPOINTS =====================

// POST /api/register — alur_apps.md: registrasi akun baru (bcrypt hash)
async fn register(axum::extract::State(s): axum::extract::State<Arc<AppState>>, axum::extract::Json(body): axum::extract::Json<serde_json::Value>) -> Json<serde_json::Value> {
    let email = body.get("email").and_then(|v| v.as_str()).unwrap_or("").trim();
    let pass = body.get("password").and_then(|v| v.as_str()).unwrap_or("");
    if email.is_empty() || pass.len() < 4 { return Json(serde_json::json!({"ok":false,"error":"email required, password min 4 chars"})); }
    let exists = sqlx::query!("SELECT id FROM master.users WHERE email=$1", email).fetch_optional(&s.pool).await.unwrap();
    if exists.is_some() { return Json(serde_json::json!({"ok":false,"error":"email already registered"})); }
    let hash = bcrypt::hash(pass, 10).unwrap_or_default();
    let phone = body.get("phone").and_then(|v| v.as_str());
    let row = sqlx::query!("INSERT INTO master.users (email, phone, password_hash, subscription_status) VALUES ($1,$2,$3,'trial') RETURNING id", email, phone, hash)
        .fetch_one(&s.pool).await;
    match row {
        Ok(r) => {
            // log the registration as a login event
            let _ = sqlx::query!("INSERT INTO master.login_history (user_id, ip_address, connection_type, status) VALUES ($1,'0.0.0.0','Register','success')", r.id).execute(&s.pool).await;
            Json(serde_json::json!({"ok":true,"id":r.id,"token":"demo"}))
        }
        Err(e) => Json(serde_json::json!({"ok":false,"error":e.to_string()})),
    }
}

// ---- Sync (offline-first): push batch + pull all ----
// Whitelisted columns per syncable table with SQL casts for safe binding.
const TS:&str="timestamp"; const NUM:&str="numeric"; const DBL:&str="double precision"; const BOOL:&str="boolean"; const INT:&str="integer";
fn sync_table(t: &str) -> Option<(&'static str, &'static [(&'static str, &'static str)])> {
    // (qualified_name, [(column, cast)]) — cast "" means bind raw
    match t {
        "transactions" => Some(("user_data.transactions", &[
            ("user_id",INT),("profile_id",INT),("transaction_type",""),("category",""),("amount",NUM),
            ("transaction_date",TS),("merchant_name",""),("description",""),("image_url",""),("raw_ocr_text",""),
            ("voice_memo_url",""),("capture_latitude",DBL),("capture_longitude",DBL),("client_id",""),("version",INT),
        ])),
        "medication_logs" => Some(("user_data.medication_logs", &[
            ("medication_id",INT),("profile_id",INT),("scheduled_time",TS),("taken_time",TS),("status",""),("notes",""),
        ])),
        "todo_tasks" => Some(("user_data.todo_tasks", &[
            ("profile_id",INT),("task_title",""),("task_description",""),("category",""),("priority",""),
            ("due_date",TS),("is_completed",BOOL),("reminder_at",TS),
        ])),
        "child_schedules" => Some(("user_data.child_schedules", &[
            ("profile_id",INT),("day_of_week",""),("start_time",""),("end_time",""),("activity_name",""),
            ("activity_type",""),("notes",""),("is_completed",BOOL),
        ])),
        "reminders" => Some(("user_data.reminders", &[
            ("profile_id",INT),("title",""),("reminder_time",TS),("repeat_days",""),("is_active",BOOL),
        ])),
        "user_locations" => Some(("user_data.user_locations", &[
            ("profile_id",INT),("latitude",DBL),("longitude",DBL),("battery_level",INT),("accuracy",DBL),("captured_at",TS),
        ])),
        "app_telemetry" => Some(("user_data.app_telemetry", &[
            ("user_id",INT),("profile_id",INT),("device_id",INT),("event_name",""),("event_category",""),
            ("duration_seconds",INT),("battery_level_at_event",INT),("network_status",""),("event_time",TS),
        ])),
        _ => None,
    }
}

fn bind_val<'q>(q: sqlx::query::Query<'q, sqlx::Postgres, sqlx::postgres::PgArguments>, v: &serde_json::Value, cast: &str) -> sqlx::query::Query<'q, sqlx::Postgres, sqlx::postgres::PgArguments> {
    if v.is_null() { return q.bind(None::<String>); }
    let s = match v { serde_json::Value::String(x)=>x.clone(), other=>other.to_string() };
    if cast.is_empty() { q.bind(s) }
    else if cast=="boolean" { q.bind(s.parse::<bool>().unwrap_or(false)) }
    else if cast=="integer" { q.bind(s.parse::<i64>().unwrap_or(0)) }
    else if cast=="numeric" || cast=="double precision" { q.bind(s.parse::<f64>().unwrap_or(0.0)) }
    else { q.bind(s) } // timestamps: send as text, cast in SQL
}

async fn insert_sync_row(pool: &sqlx::PgPool, table: &str, data: &serde_json::Value) -> Result<i64, String> {
    let (qn, cols) = match sync_table(table) { Some(v)=>v, None=>return Err("table not syncable".into()) };
    let obj = data.as_object().ok_or("data must be object")?;
    let mut names: Vec<&str> = vec![]; let mut casts: Vec<&str> = vec![]; let mut vals: Vec<&serde_json::Value> = vec![];
    for (c, cast) in cols {
        if let Some(v) = obj.get(*c) { names.push(c); casts.push(cast); vals.push(v); }
    }
    if names.is_empty() { return Err("no valid columns".into()); }
    let placeholders: Vec<String> = casts.iter().enumerate()
        .map(|(i,c)| if c.is_empty() { format!("${}", i+1) } else { format!("${}::{}", i+1, c) }).collect();
    let q = format!("INSERT INTO {} ({}) VALUES ({}) RETURNING id", qn,
        names.iter().map(|c| format!("\"{}\"", c)).collect::<Vec<_>>().join(","), placeholders.join(","));
    let mut query = sqlx::query(&q);
    for (v, c) in vals.iter().zip(casts.iter()) { query = bind_val(query, v, c); }
    let row = query.fetch_one(pool).await.map_err(|e| e.to_string())?;
    Ok(sqlx::Row::get::<i32,_>(&row, 0) as i64)
}

// POST /api/sync/push — batch upload dari klien offline (idempotent via client_id)
async fn sync_push(axum::extract::State(s): axum::extract::State<Arc<AppState>>, axum::extract::Json(body): axum::extract::Json<serde_json::Value>) -> Json<serde_json::Value> {
    let records = body.get("records").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    if records.is_empty() { return Json(serde_json::json!({"ok":false,"error":"records empty"})); }
    let mut results = vec![];
    for rec in &records {
        let table = rec.get("table").and_then(|v| v.as_str()).unwrap_or("");
        let data = rec.get("data").cloned().unwrap_or(serde_json::json!({}));
        let client_id = rec.get("client_id").and_then(|v| v.as_str()).map(|x| x.to_string());
        // idempotency: skip duplicate client_id on transactions
        if table=="transactions" {
            if let Some(cid)=&client_id {
                if let Ok(Some(row)) = sqlx::query!("SELECT id FROM user_data.transactions WHERE client_id=$1", cid).fetch_optional(&s.pool).await {
                    results.push(serde_json::json!({"client_id":cid,"id":row.id,"skipped":true})); continue;
                }
            }
        }
        match insert_sync_row(&s.pool, table, &data).await {
            Ok(id) => results.push(serde_json::json!({"client_id":client_id,"id":id,"skipped":false})),
            Err(e) => results.push(serde_json::json!({"client_id":client_id,"error":e,"skipped":false})),
        }
    }
    Json(serde_json::json!({"ok":true,"results":results}))
}

// GET /api/sync/pull?user_id=N — initial sync / ganti HP: tarik semua data user
async fn sync_pull(axum::extract::State(s): axum::extract::State<Arc<AppState>>, axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String,String>>) -> Json<serde_json::Value> {
    let uid: i32 = q.get("user_id").and_then(|v| v.parse().ok()).unwrap_or(0);
    if uid==0 { return Json(serde_json::json!({"ok":false,"error":"user_id required"})); }
    let profile_ids: Vec<i32> = sqlx::query_scalar!("SELECT id FROM master.user_profiles WHERE user_id=$1", uid).fetch_all(&s.pool).await.unwrap_or_default();
    async fn rows_json(pool:&sqlx::PgPool, q:&str) -> Vec<serde_json::Value> {
        sqlx::query_as::<_,(serde_json::Value,)>(q).fetch_all(pool).await.unwrap_or_default().into_iter().map(|r|r.0).collect()
    }
    let transactions = rows_json(&s.pool, &format!("SELECT row_to_json(t) FROM user_data.transactions t WHERE t.user_id={}", uid)).await;
    let pid_list = if profile_ids.is_empty() { "-1".to_string() } else { profile_ids.iter().map(|i|i.to_string()).collect::<Vec<_>>().join(",") };
    let medication_logs = rows_json(&s.pool, &format!("SELECT row_to_json(t) FROM user_data.medication_logs t WHERE t.profile_id IN ({})", pid_list)).await;
    let todo_tasks = rows_json(&s.pool, &format!("SELECT row_to_json(t) FROM user_data.todo_tasks t WHERE t.profile_id IN ({})", pid_list)).await;
    let child_schedules = rows_json(&s.pool, &format!("SELECT row_to_json(t) FROM user_data.child_schedules t WHERE t.profile_id IN ({})", pid_list)).await;
    let reminders = rows_json(&s.pool, &format!("SELECT row_to_json(t) FROM user_data.reminders t WHERE t.profile_id IN ({})", pid_list)).await;
    let user_locations = rows_json(&s.pool, &format!("SELECT row_to_json(t) FROM user_data.user_locations t WHERE t.profile_id IN ({}) ORDER BY t.captured_at DESC LIMIT 500", pid_list)).await;
    Json(serde_json::json!({"ok":true,"transactions":transactions,"medication_logs":medication_logs,"todo_tasks":todo_tasks,"child_schedules":child_schedules,"reminders":reminders,"user_locations":user_locations}))
}

// GET /api/alerts — mesin alert (plan.md §7): obat terlewat, stok menipis, luar zona aman, sync gagal
async fn alerts(axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let mut out: Vec<serde_json::Value> = vec![];
    // 1. obat terlewat >30 menit hari ini
    let missed = sqlx::query!(
        "SELECT m.medication_name, p.profile_name, l.scheduled_time FROM user_data.medication_logs l \
         JOIN user_data.medications m ON l.medication_id=m.id \
         JOIN master.user_profiles p ON l.profile_id=p.id \
         WHERE l.status='missed' AND l.scheduled_time::date=CURRENT_DATE")
        .fetch_all(&s.pool).await.unwrap_or_default();
    for r in missed { out.push(serde_json::json!({"level":"err","source":"medication","title":"Obat terlewat","message":format!("{} belum minum {} (jadwal {})", r.profile_name, r.medication_name, r.scheduled_time)})); }
    // obat scheduled lewat >30 menit tapi belum ada log sama sekali
    let pending = sqlx::query!(
        "SELECT m.medication_name, p.profile_name, s.slot FROM user_data.medications m \
         JOIN master.user_profiles p ON m.profile_id=p.id, \
         LATERAL unnest(string_to_array(m.schedule_times,',')) AS s(slot) \
         WHERE m.is_active AND (date_trunc('day',NOW()) + (s.slot||':00')::time) < NOW() - INTERVAL '30 minutes' \
         AND NOT EXISTS (SELECT 1 FROM user_data.medication_logs l WHERE l.medication_id=m.id AND l.scheduled_time::date=CURRENT_DATE AND l.status='taken')")
        .fetch_all(&s.pool).await.unwrap_or_default();
    for r in pending { out.push(serde_json::json!({"level":"warn","source":"medication","title":"Obat belum diminum","message":format!("{} — jadwal {} sudah lewat 30 menit", r.profile_name, r.medication_name)})); }
    // 2. stok menipis
    let low = sqlx::query!("SELECT medication_name, remaining_stock, low_stock_alert_at FROM user_data.medications WHERE is_active AND remaining_stock <= low_stock_alert_at")
        .fetch_all(&s.pool).await.unwrap_or_default();
    for r in low { out.push(serde_json::json!({"level":"warn","source":"inventory","title":"Stok obat menipis","message":format!("{} sisa {} (ambang {})", r.medication_name, r.remaining_stock.unwrap_or(0), r.low_stock_alert_at.unwrap_or(0))})); }
    // 3. geofence: lokasi terbaru child di luar safe zone
    let locs = sqlx::query!("SELECT l.profile_id, l.latitude, l.longitude, p.profile_name FROM user_data.user_locations l JOIN master.user_profiles p ON l.profile_id=p.id WHERE l.captured_at > NOW() - INTERVAL '24 hours' ORDER BY l.captured_at DESC")
        .fetch_all(&s.pool).await.unwrap_or_default();
    let zones = sqlx::query!("SELECT profile_id, zone_name, latitude, longitude, radius_meters FROM user_data.safe_zones").fetch_all(&s.pool).await.unwrap_or_default();
    let mut seen_profiles = std::collections::HashSet::new();
    for loc in &locs {
        if !seen_profiles.insert(loc.profile_id) { continue; } // hanya posisi terbaru per profil
        for z in zones.iter().filter(|z| z.profile_id==loc.profile_id) {
            let d = haversine(loc.latitude, loc.longitude, z.latitude, z.longitude);
            let radius = z.radius_meters.unwrap_or(0) as f64;
            if d > radius {
                out.push(serde_json::json!({"level":"err","source":"geofence","title":"Keluar zona aman","message":format!("{} berada {:.0}m dari {} (radius {}m)", loc.profile_name, d, z.zone_name, z.radius_meters.unwrap_or(0))}));
            }
        }
    }
    // 4. sync gagal
    let sync_err = sqlx::query!("SELECT user_id, last_error_message, updated_at FROM user_data.sync_status WHERE last_error_message IS NOT NULL")
        .fetch_all(&s.pool).await.unwrap_or_default();
    for r in sync_err { out.push(serde_json::json!({"level":"warn","source":"sync","title":"Sinkronisasi gagal","message":format!("user {}: {}", r.user_id.unwrap_or(0), r.last_error_message.unwrap_or_default())})); }
    Json(serde_json::json!(out))
}

fn haversine(lat1:f64,lon1:f64,lat2:f64,lon2:f64)->f64{
    let r=6371000.0f64; let dlat=(lat2-lat1).to_radians(); let dlon=(lon2-lon1).to_radians();
    let a=(dlat/2.0).sin().powi(2)+(lat1.to_radians().cos()*lat2.to_radians().cos()*(dlon/2.0).sin().powi(2));
    2.0*r*a.sqrt().asin()
}

// POST /api/ocr/parse — parser struk heuristik (pengganti OCR cloud; klien bisa kirim raw text)
async fn ocr_parse(axum::extract::Json(body): axum::extract::Json<serde_json::Value>) -> Json<serde_json::Value> {
    let text = body.get("text").and_then(|v| v.as_str()).unwrap_or("");
    if text.trim().is_empty() { return Json(serde_json::json!({"ok":false,"error":"text required"})); }
    // merchant: baris pertama yang bukan angka
    let merchant = text.lines().map(|l| l.trim()).find(|l| !l.is_empty() && !l.chars().next().unwrap_or(' ').is_ascii_digit()).unwrap_or("").to_string();
    // amount: angka terbesar yang plausible; prioritaskan baris mengandung "total"
    let pick = |line:&str| -> Option<f64> {
        let mut best: Option<f64> = None;
        for tok in line.split(|c:char| !(c.is_ascii_digit()||c=='.'||c==',')) {
            let clean: String = tok.chars().filter(|c| *c!=',').collect();
            if let Ok(n) = clean.replace('.',"").parse::<f64>() { if n>1000.0 && n<1e12 && best.map_or(true,|b| n>b) { best=Some(n); } }
        }
        best
    };
    let mut best: f64 = 0.0;
    for line in text.lines() {
        if let Some(n) = pick(line) {
            if line.to_lowercase().contains("total") { best = n; break; }
            if n > best { best = n; }
        }
    }
    // kategori heuristik
    let lower = text.to_lowercase();
    let category = if lower.contains("listrik")||lower.contains("pln")||lower.contains("air")||lower.contains("internet") {"Tagihan"}
        else if lower.contains("gaji")||lower.contains("transfer masuk")||lower.contains("salary") {"Pemasukan"}
        else if lower.contains("kasir")||lower.contains("total") {"Pengeluaran"} else {"Lainnya"};
    Json(serde_json::json!({"ok":true,"merchant_name":merchant,"amount":best,"category":category,"raw_ocr_text":text}))
}

async fn report_system_health(axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let rows = sqlx::query!("SELECT os_platform, active_syncing_users, avg_records_per_sync, last_connection_type FROM master.view_admin_system_health").fetch_all(&s.pool).await.unwrap_or_default();
    let v: Vec<_> = rows.iter().map(|r| serde_json::json!({"os":r.os_platform,"active_users":r.active_syncing_users,"avg_records":bd(r.avg_records_per_sync),"conn":r.last_connection_type})).collect();
    Json(serde_json::json!(v))
}
async fn report_feature_popularity(axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let rows = sqlx::query!("SELECT event_name, event_category, total_times_used, avg_usage_duration_sec FROM master.view_admin_feature_popularity").fetch_all(&s.pool).await.unwrap_or_default();
    let v: Vec<_> = rows.iter().map(|r| serde_json::json!({"event":r.event_name,"category":r.event_category,"uses":r.total_times_used,"avg_duration":bd(r.avg_usage_duration_sec)})).collect();
    Json(serde_json::json!(v))
}
