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
        .route("/api/apps_versions", get(list_apps_ver))
        .route("/api/backend_versions", get(list_backend_ver))
        .route("/api/config", get(list_config))
        .route("/api/notify_issue", get(list_notify))
        .route("/api/crud/:table", axum::routing::get(crud_list).post(crud_create).put(crud_update_all))
        .route("/api/crud/:table/:id", axum::routing::get(crud_get).put(crud_update_one).delete(crud_delete_one))
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    tracing::info!("listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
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
    let row = sqlx::query!("SELECT password_hash FROM master.users WHERE email=$1", email).fetch_optional(&s.pool).await.unwrap();
    match row {
        Some(r) => {
            let ok = bcrypt::verify(pass, &r.password_hash).unwrap_or(false);
            if ok { Json(serde_json::json!({"ok":true,"token":"demo"})) } else { Json(serde_json::json!({"ok":false,"error":"invalid password"})) }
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
    let allowed=["users","transactions","medications","child_schedules","user_locations","todo_tasks","reminders","safe_zones","user_profiles","medication_logs"];
    if !allowed.contains(&table.as_str()) { return Json(serde_json::json!({"ok":false,"error":"not allowed"})); }
    let q=format!("DELETE FROM {} WHERE id=$1", table.replace("users","master.users").replace("transactions","user_data.transactions").replace("medications","user_data.medications").replace("child_schedules","user_data.child_schedules").replace("user_locations","user_data.user_locations").replace("todo_tasks","user_data.todo_tasks").replace("reminders","user_data.reminders").replace("safe_zones","user_data.safe_zones").replace("user_profiles","master.user_profiles").replace("medication_logs","user_data.medication_logs"));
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
    let q = format!("SELECT row_to_json(t) FROM {} t WHERE id=$1", qn);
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
    let q = format!("UPDATE {} SET {} WHERE id=${}", qn, sets.join(","), cols.len()+1);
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
