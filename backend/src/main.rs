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
    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "postgres://postgres:Password09!@localhost:5006/db_assistant".into());
    let pool = PgPoolOptions::new().max_connections(5).connect(&db_url).await.unwrap();
    let state = Arc::new(AppState { pool });

    let api = api_routes().with_state(state);

    // :8080 — admin dashboard + mobile-style app + API
    let admin = Router::new()
        .route("/", get(|| async { Html(include_str!("../static/index.html")) }))
        .route("/app", get(|| async { Html(include_str!("../static/app.html")) }))
        .route("/health", get(|| async { "ok" }))
        .merge(api.clone());

    // :8070 — web user client + API (router sama, tanpa CORS)
    let web = Router::new()
        .route("/", get(|| async { Html(include_str!("../../web/index.html")) }))
        .route("/health", get(|| async { "ok" }))
        .merge(api);

    // listener web client (port 8070) — background task
    let web_addr = SocketAddr::from(([0, 0, 0, 0], 8070));
    match tokio::net::TcpListener::bind(web_addr).await {
        Ok(l) => {
            tracing::info!("web client listening on {}", web_addr);
            tokio::spawn(async move { axum::serve(l, web).await.unwrap() });
        }
        Err(e) => tracing::error!("failed to bind {}: {} (web client disabled)", web_addr, e),
    }

    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    tracing::info!("listening on {}", addr);
    let listener = match tokio::net::TcpListener::bind(addr).await {
        Ok(l) => l,
        Err(e) => {
            tracing::error!("failed to bind {}: {} (is another instance already running?)", addr, e);
            std::process::exit(1);
        }
    };
    axum::serve(listener, admin).await.unwrap();
}

fn api_routes() -> Router<Arc<AppState>> {
    Router::new()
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
        .route("/api/finance/summary", get(finance_summary))
        .route("/api/finance/family", get(finance_family))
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
        .route("/api/password/change", axum::routing::post(password_change))
        .route("/api/password/forgot", axum::routing::post(password_forgot))
        .route("/api/password/reset", axum::routing::post(password_reset))
        .route("/api/family/member", axum::routing::post(family_member_add))
        .route("/api/family/members", get(family_members))
        .route("/api/family/link", axum::routing::post(family_link))
        .route("/api/family/requests", get(family_requests))
        .route("/api/family/requests/:id/status", axum::routing::post(family_request_status))
        .route("/api/family/overview", get(family_overview))
        .route("/api/family/finance_tree", get(family_finance_tree))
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
        .route("/api/crud/:table/columns", get(crud_columns))
        .route("/api/crud/:table/:id", axum::routing::get(crud_get).put(crud_update_one).delete(crud_delete_one))
}

async fn list_users(axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let rows = sqlx::query!("SELECT id, email, subscription_status FROM master.users").fetch_all(&s.pool).await.unwrap();
    let v: Vec<_> = rows.iter().map(|r| serde_json::json!({"id":r.id,"email":r.email,"status":r.subscription_status})).collect();
    Json(serde_json::json!(v))
}
async fn login(axum::extract::State(s): axum::extract::State<Arc<AppState>>, axum::extract::Json(body): axum::extract::Json<serde_json::Value>) -> Json<serde_json::Value> {
    let ident = body.get("email").and_then(|v| v.as_str()).unwrap_or("");
    let pass = body.get("password").and_then(|v| v.as_str()).unwrap_or("");
    let row = match sqlx::query!("SELECT id, password_hash, parent_user_id FROM master.users WHERE email=$1 OR username=$1", ident).fetch_optional(&s.pool).await {
        Ok(row) => row,
        Err(error) => {
            tracing::error!("login user lookup failed: {error}");
            return Json(serde_json::json!({"ok":false,"error":"login service unavailable"}));
        }
    };
    match row {
        Some(r) => {
            let ok = bcrypt::verify(pass, &r.password_hash).unwrap_or(false);
            // anggota keluarga login → masuk ke akun induk (data tetap terpusat di parent)
            let eff_id = r.parent_user_id.unwrap_or(r.id);
            if ok { Json(serde_json::json!({"ok":true,"token":"demo","user_id":eff_id,"member":r.parent_user_id.is_some()})) } else { Json(serde_json::json!({"ok":false,"error":"invalid password"})) }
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
// GET /api/finance/summary?user_id=&profile_id= — rekap keuangan scope tertentu + plan vs realisasi
async fn finance_summary(axum::extract::State(s): axum::extract::State<Arc<AppState>>, axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String,String>>) -> Json<serde_json::Value> {
    let uid: i32 = q.get("user_id").and_then(|v| v.parse().ok()).unwrap_or(0);
    // profile_id: absent=semua, "null"=akun umum (IS NULL), angka=profil tsb
    let pid_param = q.get("profile_id").map(|s| s.as_str());
    let pid_num = pid_param.and_then(|s| s.parse::<i32>().ok());
    let mstart = q.get("month").cloned().unwrap_or_else(|| chrono::Utc::now().format("%Y-%m").to_string());
    let month_start = format!("{}-01", mstart);
    let (pf, mph) = match pid_param {
        None => ("", "$2"),
        Some("null") => (" AND profile_id IS NULL", "$2"),
        Some(_) => (" AND profile_id=$2", "$3"),
    };
    let sql = format!(" FROM user_data.transactions WHERE user_id=$1{} AND transaction_date >= {}::date AND transaction_date < ({}::date + interval '1 month')", pf, mph, mph);
    macro_rules! bindbase {
        ($query:expr) => {{
            let mut qq = $query.bind(uid);
            if pid_num.is_some() { qq = qq.bind(pid_num.unwrap()); }
            qq.bind(month_start.clone())
        }};
    }
    let qsum = format!("SELECT COALESCE(SUM(amount) FILTER (WHERE transaction_type='income'),0)::float8 inc, COALESCE(SUM(amount) FILTER (WHERE transaction_type<>'income'),0)::float8 exp, COUNT(*)::bigint cnt {}", sql);
    let row = bindbase!(sqlx::query_as::<_, (f64,f64,i64)>(&qsum)).fetch_one(&s.pool).await;
    let qcat = format!("SELECT COALESCE(category,'Lainnya') cat, transaction_type ty, SUM(amount)::float8 amt, COUNT(*)::bigint n {} GROUP BY 1,2 ORDER BY amt DESC", sql);
    let cats = bindbase!(sqlx::query_as::<_, (String,String,f64,i64)>(&qcat)).fetch_all(&s.pool).await.unwrap_or_default();
    // plans + realisasi
    let qplan = "SELECT id, profile_id, category, planned_amount::float8, period_month::text, notes FROM user_data.finance_plans WHERE user_id=$1 AND is_active AND (period_month IS NULL OR period_month=$2::date)".to_string();
    let plans_raw = sqlx::query_as::<_, (i32,Option<i32>,String,f64,Option<String>,Option<String>)>(&qplan).bind(uid).bind(month_start.clone()).fetch_all(&s.pool).await.unwrap_or_default();
    let mut plans = Vec::new();
    for (id,ppid,cat,planned,pm,notes) in plans_raw {
        if let Some(want)=pid_num { if ppid!=Some(want) && ppid.is_some() { continue } }
        // actual = pengeluaran kategori tsb dalam scope
        let (paf, pam) = match pid_param {
            None => ("", "$3"),
            Some("null") => (" AND profile_id IS NULL", "$3"),
            Some(_) => (" AND profile_id=$3", "$4"),
        };
        let qa = format!("SELECT COALESCE(SUM(amount),0)::float8 FROM user_data.transactions WHERE user_id=$1 AND category=$2 AND transaction_type<>'income' AND transaction_date>={}::date AND transaction_date<({}::date+interval '1 month'){}", pam, pam, paf);
        let mut q = sqlx::query_scalar::<_,f64>(&qa).bind(uid).bind(&cat);
        if pid_num.is_some() { q=q.bind(pid_num.unwrap()); }
        let actual = q.bind(month_start.clone()).fetch_one(&s.pool).await.unwrap_or(0.0);
        plans.push(serde_json::json!({"id":id,"profile_id":ppid,"category":cat,"planned":planned,"actual":actual,"period_month":pm,"notes":notes}));
    }
    let (inc,exp,_cnt) = row.unwrap_or((0.0,0.0,0));
    Json(serde_json::json!({
        "ok":true,"user_id":uid,"profile_id":pid_num,"month":mstart,
        "income":inc,"expense":exp,"balance":inc-exp,
        "by_category":cats.iter().map(|(c,t,a,n)| serde_json::json!({"category":c,"type":t,"amount":a,"count":n})).collect::<Vec<_>>(),
        "plans":plans
    }))
}

// GET /api/finance/family?user_id= — akumulasi keuangan semua profil ke akun orang tua
async fn finance_family(axum::extract::State(s): axum::extract::State<Arc<AppState>>, axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String,String>>) -> Json<serde_json::Value> {
    let uid: i32 = q.get("user_id").and_then(|v| v.parse().ok()).unwrap_or(0);
    // multi-generasi: semua user_id dalam pohon keluarga (root + keturunan)
    let uids = family_user_ids(&s.pool, uid).await;
    let rows = sqlx::query_as::<_, (i32,String,String,f64,f64,i64)>(
        "SELECT p.id, p.profile_name, p.age_group,
           COALESCE(SUM(t.amount) FILTER (WHERE t.transaction_type='income'),0)::float8,
           COALESCE(SUM(t.amount) FILTER (WHERE t.transaction_type<>'income'),0)::float8,
           COUNT(t.id)::bigint
         FROM master.user_profiles p
         LEFT JOIN user_data.transactions t ON t.profile_id=p.id AND t.user_id = ANY($1)
           AND t.transaction_date >= date_trunc('month', now())
         WHERE p.user_id = ANY($1) GROUP BY p.id, p.profile_name, p.age_group ORDER BY p.id"
    ).bind(&uids).fetch_all(&s.pool).await.unwrap_or_default();
    let acc = sqlx::query_as::<_, (f64,f64,i64)>(
        "SELECT COALESCE(SUM(amount) FILTER (WHERE transaction_type='income'),0)::float8,
                COALESCE(SUM(amount) FILTER (WHERE transaction_type<>'income'),0)::float8, COUNT(*)::bigint
         FROM user_data.transactions WHERE user_id = ANY($1) AND profile_id IS NULL
           AND transaction_date >= date_trunc('month', now())"
    ).bind(&uids).fetch_one(&s.pool).await.unwrap_or((0.0,0.0,0));
    let profiles: Vec<_> = rows.iter().map(|(id,n,g,i,e,c)| serde_json::json!({
        "profile_id":id,"name":n,"age_group":g,"income":i,"expense":e,"balance":i-e,"count":c})).collect();
    Json(serde_json::json!({"ok":true,"user_id":uid,"account":{"income":acc.0,"expense":acc.1,"balance":acc.0-acc.1,"count":acc.2},"profiles":profiles}))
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
    let v: Vec<_> = rows.iter().map(|r| serde_json::json!({"id":r.id,"key":r.config_key,"value":r.config_value})).collect();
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
        "finance_plans" => Some("user_data.finance_plans"),
        "family_events" => Some("user_data.family_events"),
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
    match sqlx::query_as::<_, (serde_json::Value,)>(&q).fetch_all(&s.pool).await {
        Ok(rows) => Json(serde_json::json!(rows.into_iter().map(|r| r.0).collect::<Vec<_>>())),
        Err(e) => Json(serde_json::json!({"ok":false,"error":e.to_string()})),
    }
}
async fn crud_get(axum::extract::Path((table,id)): axum::extract::Path<(String,String)>, axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let qn = match table_name(&table) { Some(v)=>v, None=>return Json(serde_json::json!({"ok":false,"error":"unknown table"})) };
    let q = format!("SELECT row_to_json(t) FROM {} t WHERE t.id::text=$1", qn);
    let row: Option<(serde_json::Value,)> = sqlx::query_as(&q).bind(id).fetch_optional(&s.pool).await.unwrap_or(None);
    Json(serde_json::json!(row.map(|r| r.0)))
}
async fn col_casts(pool: &sqlx::PgPool, qn: &str) -> std::collections::HashMap<String, String> {
    let parts: Vec<&str> = qn.split('.').collect();
    let schema = parts.first().copied().unwrap_or("public");
    let table = parts.get(1).copied().unwrap_or(qn);
    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT column_name, data_type FROM information_schema.columns WHERE table_schema=$1 AND table_name=$2"
    ).bind(schema).bind(table).fetch_all(pool).await.unwrap_or_default();
    rows.into_iter().map(|(c, t)| {
        let cast = match t.as_str() {
            "smallint" | "integer" | "bigint" => "::numeric", // numeric->int assignment cast me-round, bukan error
            "numeric" => "::numeric",
            "real" | "double precision" => "::double precision",
            "boolean" => "::boolean",
            "timestamp without time zone" => "::timestamp",
            "timestamp with time zone" => "::timestamptz",
            "date" => "::date",
            "time without time zone" => "::time",
            "time with time zone" => "::timetz",
            "uuid" => "::uuid",
            "json" | "jsonb" => "::jsonb",
            _ => "",
        };
        (c, cast.to_string())
    }).collect()
}

async fn crud_columns(axum::extract::Path(table): axum::extract::Path<String>, axum::extract::State(s): axum::extract::State<Arc<AppState>>) -> Json<serde_json::Value> {
    let qn = match table_name(&table) { Some(v)=>v, None=>return Json(serde_json::json!({"ok":false,"error":"unknown table"})) };
    let parts: Vec<&str> = qn.split('.').collect();
    let schema = parts.first().copied().unwrap_or("public");
    let tname = parts.get(1).copied().unwrap_or(qn);
    let rows: Vec<(String, String, String, Option<i32>, Option<String>)> = match sqlx::query_as(
        "SELECT column_name, data_type, is_nullable, character_maximum_length, column_default \
         FROM information_schema.columns WHERE table_schema=$1 AND table_name=$2 ORDER BY ordinal_position"
    ).bind(schema).bind(tname).fetch_all(&s.pool).await {
        Ok(rows) => rows,
        Err(e) => return Json(serde_json::json!({"ok":false,"error":e.to_string()})),
    };
    let foreign_keys: Vec<(String, String, String, String)> = match sqlx::query_as(
        "SELECT kcu.column_name, ccu.table_schema, ccu.table_name, ccu.column_name \
         FROM information_schema.table_constraints tc \
         JOIN information_schema.key_column_usage kcu \
           ON tc.constraint_catalog=kcu.constraint_catalog \
          AND tc.constraint_schema=kcu.constraint_schema \
          AND tc.constraint_name=kcu.constraint_name \
          AND tc.table_schema=kcu.table_schema AND tc.table_name=kcu.table_name \
          JOIN information_schema.constraint_column_usage ccu \
            ON ccu.constraint_catalog=tc.constraint_catalog \
           AND ccu.constraint_schema=tc.constraint_schema \
           AND ccu.constraint_name=tc.constraint_name \
         WHERE tc.constraint_type='FOREIGN KEY' AND tc.table_schema=$1 AND tc.table_name=$2"
    ).bind(schema).bind(tname).fetch_all(&s.pool).await {
        Ok(rows) => rows,
        Err(e) => return Json(serde_json::json!({"ok":false,"error":e.to_string()})),
    };
    let references: std::collections::HashMap<String, serde_json::Value> = foreign_keys.into_iter()
        .map(|(column, ref_schema, ref_table, ref_column)| {
            (column, serde_json::json!({"schema":ref_schema,"table":ref_table,"column":ref_column}))
        }).collect();
    let mut cols: Vec<_> = rows.into_iter().filter(|(c,_,_,_,_)| c!="id" && c!="password_hash").map(|(c,t,n,l,d)| {
        let mut col = serde_json::json!({
            "name":c,"type":t,"required":n=="NO","has_default":d.is_some(),"max_length":l
        });
        if let Some(reference) = references.get(&c) {
            col["references"] = reference.clone();
        }
        col
    }).collect();
    if qn == "master.users" {
        cols.push(serde_json::json!({"name":"password","type":"password","required":false,"has_default":false,"max_length":null}));
    }
    Json(serde_json::json!({"ok":true,"columns":cols}))
}

// Untuk master.users: field `password` di-hash ke password_hash; password_hash tidak bisa di-set langsung.
fn prep_user_body(qn: &str, obj: &mut serde_json::Map<String, serde_json::Value>, is_create: bool) -> Result<(), String> {
    if qn != "master.users" { return Ok(()); }
    obj.remove("password_hash");
    if is_create {
        let em = obj.get("email").and_then(|v| v.as_str()).unwrap_or("").trim();
        let un = obj.get("username").and_then(|v| v.as_str()).unwrap_or("").trim();
        if em.is_empty() && un.is_empty() { return Err("email atau username wajib diisi".into()); }
    }
    let pw = obj.remove("password").and_then(|v| v.as_str().map(|s| s.to_string())).unwrap_or_default();
    if pw.is_empty() {
        if is_create { return Err("password wajib diisi".into()); }
        return Ok(());
    }
    if pw.len() < 4 { return Err("password min 4 karakter".into()); }
    let hash = bcrypt::hash(&pw, 10).map_err(|e| e.to_string())?;
    obj.insert("password_hash".into(), serde_json::json!(hash));
    Ok(())
}

async fn crud_create(axum::extract::Path(table): axum::extract::Path<String>, axum::extract::State(s): axum::extract::State<Arc<AppState>>, axum::extract::Json(body): axum::extract::Json<serde_json::Value>) -> Json<serde_json::Value> {
    let qn = match table_name(&table) { Some(v)=>v, None=>return Json(serde_json::json!({"ok":false,"error":"unknown table"})) };
    let mut obj = body.as_object().cloned().unwrap_or_default();
    if let Err(e) = prep_user_body(qn, &mut obj, true) { return Json(serde_json::json!({"ok":false,"error":e})); }
    if obj.is_empty() { return Json(serde_json::json!({"ok":false,"error":"empty body"})); }
    let cols: Vec<&String> = obj.keys().collect();
    let casts = col_casts(&s.pool, qn).await;
    let placeholders: Vec<String> = cols.iter().enumerate().map(|(i,c)| format!("${}{}", i+1, casts.get(*c).map(|s|s.as_str()).unwrap_or(""))).collect();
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
    let mut obj = body.as_object().cloned().unwrap_or_default();
    if let Err(e) = prep_user_body(qn, &mut obj, false) { return Json(serde_json::json!({"ok":false,"error":e})); }
    if obj.is_empty() { return Json(serde_json::json!({"ok":false,"error":"empty body"})); }
    let cols: Vec<&String> = obj.keys().collect();
    let casts = col_casts(&s.pool, qn).await;
    let sets: Vec<String> = cols.iter().enumerate().map(|(i,c)| format!("\"{}\"=${}{}", c, i+1, casts.get(*c).map(|s|s.as_str()).unwrap_or(""))).collect();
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

fn registration_profiles(
    profile_name: String,
    age_group: &str,
    family_template: bool,
    primary_role: &str,
) -> Result<Vec<(String, String)>, &'static str> {
    if !family_template {
        return Ok(vec![(profile_name, age_group.to_string())]);
    }

    let other_parent = match primary_role {
        "father" => "Ibu",
        "mother" => "Ayah",
        _ => return Err("peran profil utama harus Ayah atau Ibu"),
    };
    let primary_name = if profile_name.is_empty() {
        if primary_role == "father" { "Ayah" } else { "Ibu" }.to_string()
    } else {
        profile_name
    };

    Ok(vec![
        (primary_name, "adult".to_string()),
        (other_parent.to_string(), "adult".to_string()),
        ("Anak laki-laki 1".to_string(), "child".to_string()),
        ("Anak laki-laki 2".to_string(), "child".to_string()),
        ("Kakek".to_string(), "senior".to_string()),
        ("Nenek".to_string(), "senior".to_string()),
    ])
}

// POST /api/register — create an immediately usable trial account and its initial profiles.
async fn register(axum::extract::State(s): axum::extract::State<Arc<AppState>>, axum::extract::Json(body): axum::extract::Json<serde_json::Value>) -> Json<serde_json::Value> {
    let email = body.get("email").and_then(|v| v.as_str()).unwrap_or("").trim();
    let username = body.get("username").and_then(|v| v.as_str()).unwrap_or("").trim();
    let pass = body.get("password").and_then(|v| v.as_str()).unwrap_or("");
    if (email.is_empty() && username.is_empty()) || pass.len() < 4 { return Json(serde_json::json!({"ok":false,"error":"email atau username wajib, password min 4 chars"})); }
    let exists = sqlx::query!("SELECT id FROM master.users WHERE email=$1 OR username=$2", email, username).fetch_optional(&s.pool).await.unwrap();
    if exists.is_some() { return Json(serde_json::json!({"ok":false,"error":"email/username sudah terdaftar"})); }
    let hash = match bcrypt::hash(pass, 10) {
        Ok(hash) => hash,
        Err(e) => return Json(serde_json::json!({"ok":false,"error":format!("gagal mengamankan password: {e}")})),
    };
    let phone = body.get("phone").and_then(|v| v.as_str()).map(str::to_string);
    let uname = if username.is_empty() { None } else { Some(username.to_string()) };
    let em = if email.is_empty() { None } else { Some(email.to_string()) };
    let strf = |k:&str| body.get(k).and_then(|v| v.as_str()).map(|x| x.trim().to_string()).filter(|x| !x.is_empty());
    let bd = strf("birth_date").and_then(|d| chrono::NaiveDate::parse_from_str(&d, "%Y-%m-%d").ok());
    let gender = strf("gender"); let occupation = strf("occupation"); let religion = strf("religion");
    let address = strf("address"); let emergency = strf("emergency_contact");
    let family_template = body.get("family_template").and_then(|v| v.as_bool()).unwrap_or(false);
    let primary_role = body.get("primary_role").and_then(|v| v.as_str()).unwrap_or("father").trim().to_ascii_lowercase();
    if family_template && primary_role != "father" && primary_role != "mother" {
        return Json(serde_json::json!({"ok":false,"error":"peran profil utama harus Ayah atau Ibu"}));
    }
    let default_name = email.split('@').next().filter(|x| !x.is_empty())
        .or_else(|| if username.is_empty() { None } else { Some(username) })
        .unwrap_or("User");
    let profile_name = strf("profile_name").unwrap_or_else(|| {
        if family_template {
            if primary_role == "mother" { "Ibu" } else { "Ayah" }.to_string()
        } else {
            default_name.to_string()
        }
    });
    if profile_name.chars().count() > 100 {
        return Json(serde_json::json!({"ok":false,"error":"nama profil maksimal 100 karakter"}));
    }
    let age_group = body.get("age_group").and_then(|v| v.as_str()).unwrap_or("adult");
    let profiles = match registration_profiles(profile_name, age_group, family_template, &primary_role) {
        Ok(profiles) => profiles,
        Err(error) => return Json(serde_json::json!({"ok":false,"error":error})),
    };

    let mut tx = match s.pool.begin().await {
        Ok(tx) => tx,
        Err(e) => return Json(serde_json::json!({"ok":false,"error":format!("gagal memulai registrasi: {e}")})),
    };
    let user_id = match sqlx::query_scalar::<_, i32>(
        "INSERT INTO master.users (email, username, phone, password_hash, subscription_status, birth_date, gender, occupation, religion, address, emergency_contact) VALUES ($1,$2,$3,$4,'trial',$5::date,$6,$7,$8,$9,$10) RETURNING id"
    )
        .bind(em).bind(uname).bind(phone).bind(hash).bind(bd).bind(gender).bind(occupation)
        .bind(religion).bind(address).bind(emergency)
        .fetch_one(&mut *tx).await
    {
        Ok(id) => id,
        Err(e) => return Json(serde_json::json!({"ok":false,"error":format!("gagal membuat akun: {e}")})),
    };
    if let Err(e) = sqlx::query(
        "INSERT INTO master.login_history (user_id, ip_address, connection_type, status) VALUES ($1,'0.0.0.0','Register','success')"
    ).bind(user_id).execute(&mut *tx).await {
        return Json(serde_json::json!({"ok":false,"error":format!("gagal mencatat registrasi: {e}")}));
    }
    for (name, group) in &profiles {
        if let Err(e) = sqlx::query(
            "INSERT INTO master.user_profiles (user_id, profile_name, age_group) VALUES ($1,$2,$3)"
        ).bind(user_id).bind(name).bind(group).execute(&mut *tx).await {
            return Json(serde_json::json!({"ok":false,"error":format!("gagal membuat profil keluarga: {e}")}));
        }
    }
    if let Err(e) = tx.commit().await {
        return Json(serde_json::json!({"ok":false,"error":format!("gagal menyelesaikan registrasi: {e}")}));
    }
    Json(serde_json::json!({
        "ok":true,"id":user_id,"token":"demo","status":"trial",
        "family_template":family_template,"profile_count":profiles.len()
    }))
}

#[cfg(test)]
mod registration_tests {
    use super::{registration_profiles, sync_table};

    #[test]
    fn family_template_creates_all_six_roles_and_supports_either_parent() {
        let father = registration_profiles("Budi".into(), "adult", true, "father").unwrap();
        assert_eq!(father, vec![
            ("Budi".into(), "adult".into()),
            ("Ibu".into(), "adult".into()),
            ("Anak laki-laki 1".into(), "child".into()),
            ("Anak laki-laki 2".into(), "child".into()),
            ("Kakek".into(), "senior".into()),
            ("Nenek".into(), "senior".into()),
        ]);

        let mother = registration_profiles("Siti".into(), "adult", true, "mother").unwrap();
        assert_eq!(mother[0], ("Siti".into(), "adult".into()));
        assert_eq!(mother[1], ("Ayah".into(), "adult".into()));
        assert_eq!(mother.len(), 6);
    }

    #[test]
    fn default_registration_keeps_a_single_profile() {
        assert_eq!(
            registration_profiles("budi".into(), "adult", false, "father").unwrap(),
            vec![("budi".into(), "adult".into())]
        );
    }

    #[test]
    fn family_template_rejects_unknown_primary_role() {
        assert!(registration_profiles("Budi".into(), "adult", true, "child").is_err());
    }

    #[test]
    fn refill_requests_are_create_sync_only_and_keep_status_server_managed() {
        let (table, columns) = sync_table("family_requests").unwrap();
        assert_eq!(table, "user_data.family_requests");
        assert!(columns.iter().any(|(name, _)| *name == "medication_id"));
        assert!(!columns.iter().any(|(name, _)| *name == "status"));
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
        "family_requests" => Some(("user_data.family_requests", &[
            ("client_id",""),("user_id",INT),("profile_id",INT),("medication_id",INT),
            ("request_type",""),("title",""),("details",""),
        ])),
        "child_schedules" => Some(("user_data.child_schedules", &[
            ("profile_id",INT),("day_of_week",""),("start_time","time"),("end_time","time"),("activity_name",""),
            ("activity_type",""),("notes",""),("is_completed",BOOL),
        ])),
        "reminders" => Some(("user_data.reminders", &[
            ("profile_id",INT),("title",""),("reminder_time","time"),("repeat_days",""),("is_active",BOOL),
        ])),
        "user_locations" => Some(("user_data.user_locations", &[
            ("profile_id",INT),("latitude",DBL),("longitude",DBL),("battery_level",DBL),("accuracy",DBL),("captured_at",TS),
        ])),
        "app_telemetry" => Some(("user_data.app_telemetry", &[
            ("user_id",INT),("profile_id",INT),("device_id",INT),("event_name",""),("event_category",""),
            ("duration_seconds",DBL),("battery_level_at_event",DBL),("network_status",""),("event_time",TS),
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
    if table=="family_requests" {
        validate_family_refill_request(pool, data).await?;
    }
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

async fn validate_family_refill_request(pool: &sqlx::PgPool, data: &serde_json::Value) -> Result<(), String> {
    let id = |key: &str| data.get(key).and_then(|v| {
        v.as_i64().or_else(|| v.as_str().and_then(|s| s.parse::<i64>().ok()))
    }).and_then(|n| i32::try_from(n).ok()).filter(|n| *n > 0);
    let user_id = id("user_id").ok_or("user_id is required")?;
    let profile_id = id("profile_id").ok_or("profile_id is required")?;
    let medication_id = id("medication_id").ok_or("medication_id is required")?;
    let request_type = data.get("request_type").and_then(|v| v.as_str()).unwrap_or("");
    let client_id = data.get("client_id").and_then(|v| v.as_str()).unwrap_or("");
    let title = data.get("title").and_then(|v| v.as_str()).unwrap_or("").trim();
    if request_type != "medication_refill" || client_id.is_empty() || title.is_empty() {
        return Err("invalid refill request".into());
    }

    let belongs_to_family = sqlx::query_scalar::<_, bool>(
        "WITH RECURSIVE family(id) AS (
            SELECT id FROM master.users WHERE id=$1
            UNION
            SELECT u.id FROM master.users u JOIN family f ON u.parent_user_id=f.id
         )
         SELECT EXISTS(
            SELECT 1 FROM master.user_profiles p
            WHERE p.id=$2 AND p.age_group='senior' AND p.user_id IN (SELECT id FROM family)
         )"
    ).bind(user_id).bind(profile_id).fetch_one(pool).await.map_err(|e| e.to_string())?;
    if !belongs_to_family {
        return Err("refill requests are only available to senior profiles in this family".into());
    }

    let medication_matches = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM user_data.medications WHERE id=$1 AND profile_id=$2 AND is_active)"
    ).bind(medication_id).bind(profile_id).fetch_one(pool).await.map_err(|e| e.to_string())?;
    if !medication_matches {
        return Err("active medication does not belong to this profile".into());
    }
    Ok(())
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
        } else if table=="family_requests" {
            if let Some(cid)=&client_id {
                if let Ok(Some(id)) = sqlx::query_scalar::<_, i32>("SELECT id FROM user_data.family_requests WHERE client_id=$1")
                    .bind(cid).fetch_optional(&s.pool).await {
                    results.push(serde_json::json!({"client_id":cid,"id":id,"skipped":true})); continue;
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

async fn family_requests(
    axum::extract::State(s): axum::extract::State<Arc<AppState>>,
    axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String,String>>,
) -> Json<serde_json::Value> {
    let user_id: i32 = q.get("user_id").and_then(|v| v.parse().ok()).unwrap_or(0);
    if user_id <= 0 {
        return Json(serde_json::json!({"ok":false,"error":"user_id required"}));
    }
    let rows = sqlx::query_as::<_, (serde_json::Value,)>(
        "SELECT jsonb_build_object(
            'id',r.id,'user_id',r.user_id,'profile_id',r.profile_id,
            'profile_name',p.profile_name,'medication_id',r.medication_id,
            'medication_name',m.medication_name,'request_type',r.request_type,
            'title',r.title,'details',r.details,'status',r.status,
            'created_at',r.created_at,'updated_at',r.updated_at
         )
         FROM user_data.family_requests r
         JOIN master.user_profiles p ON p.id=r.profile_id
         LEFT JOIN user_data.medications m ON m.id=r.medication_id
         WHERE r.user_id=$1
         ORDER BY (r.status='pending') DESC, r.created_at DESC"
    ).bind(user_id).fetch_all(&s.pool).await;
    match rows {
        Ok(rows) => Json(serde_json::json!(rows.into_iter().map(|row| row.0).collect::<Vec<_>>())),
        Err(e) => Json(serde_json::json!({"ok":false,"error":e.to_string()})),
    }
}

async fn family_request_status(
    axum::extract::Path(id): axum::extract::Path<i32>,
    axum::extract::State(s): axum::extract::State<Arc<AppState>>,
    axum::extract::Json(body): axum::extract::Json<serde_json::Value>,
) -> Json<serde_json::Value> {
    let user_id = body.get("user_id").and_then(|v| v.as_i64()).and_then(|n| i32::try_from(n).ok()).unwrap_or(0);
    let status = body.get("status").and_then(|v| v.as_str()).unwrap_or("");
    if user_id <= 0 || !["handled", "rejected"].contains(&status) {
        return Json(serde_json::json!({"ok":false,"error":"invalid request status"}));
    }
    match sqlx::query(
        "UPDATE user_data.family_requests SET status=$1, updated_at=CURRENT_TIMESTAMP
         WHERE id=$2 AND user_id=$3 AND (status='pending' OR status=$1)"
    ).bind(status).bind(id).bind(user_id).execute(&s.pool).await {
        Ok(result) if result.rows_affected() == 1 => Json(serde_json::json!({"ok":true})),
        Ok(_) => Json(serde_json::json!({"ok":false,"error":"request not found or already handled"})),
        Err(e) => Json(serde_json::json!({"ok":false,"error":e.to_string()})),
    }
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

// ===================== PASSWORD MANAGEMENT =====================
async fn hash_and_set(s: &Arc<AppState>, user_id: i32, new_pass: &str) -> Result<(), String> {
    if new_pass.len() < 4 { return Err("password min 4 chars".into()); }
    let hash = bcrypt::hash(new_pass, 10).map_err(|e| e.to_string())?;
    sqlx::query!("UPDATE master.users SET password_hash=$1, updated_at=now() WHERE id=$2", hash, user_id)
        .execute(&s.pool).await.map_err(|e| e.to_string())?;
    Ok(())
}

// POST /api/password/change — user ganti password sendiri (verifikasi password lama)
async fn password_change(axum::extract::State(s): axum::extract::State<Arc<AppState>>, axum::extract::Json(body): axum::extract::Json<serde_json::Value>) -> Json<serde_json::Value> {
    let uid = body.get("user_id").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
    let old = body.get("old_password").and_then(|v| v.as_str()).unwrap_or("");
    let new = body.get("new_password").and_then(|v| v.as_str()).unwrap_or("");
    let row = sqlx::query!("SELECT password_hash FROM master.users WHERE id=$1", uid).fetch_optional(&s.pool).await.unwrap_or(None);
    let Some(r) = row else { return Json(serde_json::json!({"ok":false,"error":"user not found"})); };
    if !bcrypt::verify(old, &r.password_hash).unwrap_or(false) {
        return Json(serde_json::json!({"ok":false,"error":"old password salah"}));
    }
    match hash_and_set(&s, uid, new).await {
        Ok(_) => Json(serde_json::json!({"ok":true})),
        Err(e) => Json(serde_json::json!({"ok":false,"error":e})),
    }
}

// POST /api/password/forgot — lupa password: verifikasi email + no. HP terdaftar
async fn password_forgot(axum::extract::State(s): axum::extract::State<Arc<AppState>>, axum::extract::Json(body): axum::extract::Json<serde_json::Value>) -> Json<serde_json::Value> {
    let ident = body.get("email").and_then(|v| v.as_str()).unwrap_or("").trim();
    let phone = body.get("phone").and_then(|v| v.as_str()).unwrap_or("").trim();
    let new = body.get("new_password").and_then(|v| v.as_str()).unwrap_or("");
    let row = sqlx::query!("SELECT id, phone FROM master.users WHERE email=$1 OR username=$1", ident).fetch_optional(&s.pool).await.unwrap_or(None);
    let Some(r) = row else { return Json(serde_json::json!({"ok":false,"error":"akun tidak terdaftar"})); };
    let stored = r.phone.unwrap_or_default().replace([' ','-'], "");
    let given = phone.replace([' ','-'], "");
    // longgar: nomor persis sama ATAU 4 digit terakhir cocok (demo — produksi pakai OTP)
    let ok = stored == given
        || (stored.len() >= 4 && given.len() >= 4 && stored.ends_with(&given[given.len()-4..]));
    if stored.is_empty() || !ok {
        return Json(serde_json::json!({"ok":false,"error":"no. HP tidak cocok"}));
    }
    match hash_and_set(&s, r.id, new).await {
        Ok(_) => Json(serde_json::json!({"ok":true})),
        Err(e) => Json(serde_json::json!({"ok":false,"error":e})),
    }
}

// POST /api/password/reset — reset oleh admin (tanpa password lama)
async fn password_reset(axum::extract::State(s): axum::extract::State<Arc<AppState>>, axum::extract::Json(body): axum::extract::Json<serde_json::Value>) -> Json<serde_json::Value> {
    let ident = body.get("email").and_then(|v| v.as_str()).unwrap_or("").trim();
    let new = body.get("new_password").and_then(|v| v.as_str()).unwrap_or("");
    let row = sqlx::query!("SELECT id FROM master.users WHERE email=$1 OR username=$1", ident).fetch_optional(&s.pool).await.unwrap_or(None);
    let Some(r) = row else { return Json(serde_json::json!({"ok":false,"error":"akun tidak terdaftar"})); };
    match hash_and_set(&s, r.id, new).await {
        Ok(_) => Json(serde_json::json!({"ok":true})),
        Err(e) => Json(serde_json::json!({"ok":false,"error":e})),
    }
}

// POST /api/family/member — orang tua menambah anggota: buat users row (parent_user_id) + user_profiles tertaut
async fn family_member_add(axum::extract::State(s): axum::extract::State<Arc<AppState>>, axum::extract::Json(body): axum::extract::Json<serde_json::Value>) -> Json<serde_json::Value> {
    let parent_id: i32 = body.get("parent_user_id").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
    let name = body.get("profile_name").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    let agroup = body.get("age_group").and_then(|v| v.as_str()).unwrap_or("child");
    if parent_id == 0 || name.is_empty() { return Json(serde_json::json!({"ok":false,"error":"parent_user_id & profile_name wajib"})); }
    // member_role opsional (mis. 'senior' untuk kakek/nenek walau profil adult) — default ikut age_group
    let role = body.get("member_role").and_then(|v| v.as_str())
        .filter(|r| ["adult","child","senior"].contains(r))
        .unwrap_or(agroup).to_string();
    if !["adult","child","senior"].contains(&role.as_str()) { return Json(serde_json::json!({"ok":false,"error":"role harus adult|child|senior"})); }
    let parent = sqlx::query!("SELECT id FROM master.users WHERE id=$1", parent_id).fetch_optional(&s.pool).await.unwrap_or(None);
    if parent.is_none() { return Json(serde_json::json!({"ok":false,"error":"parent tidak ditemukan"})); }
    // username opsional → auto-generate dari nama; harus unik
    let mut username = body.get("username").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    if username.is_empty() {
        let base: String = name.to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect();
        username = format!("{}_{}", base.chars().take(20).collect::<String>(), parent_id);
    }
    let dup = sqlx::query!("SELECT id FROM master.users WHERE username=$1", username).fetch_optional(&s.pool).await.unwrap_or(None);
    if dup.is_some() { return Json(serde_json::json!({"ok":false,"error":"username sudah dipakai"})); }
    // password opsional → random 8 hex (bisa diganti member nanti via ganti password)
    let pass = body.get("password").and_then(|v| v.as_str()).unwrap_or("");
    let pass = if pass.len() >= 4 { pass.to_string() } else {
        format!("{:08x}", (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as u64) ^ (parent_id as u64))
    };
    let hash = bcrypt::hash(&pass, 10).unwrap_or_default();
    let phone = body.get("phone").and_then(|v| v.as_str());
    let pin = body.get("pin_security").and_then(|v| v.as_str()).map(|x| x.chars().take(4).collect::<String>()).filter(|x| !x.is_empty());
    let email = body.get("email").and_then(|v| v.as_str()).map(|x| x.trim().to_string()).filter(|x| !x.is_empty());
    let em: Option<&str> = email.as_deref();
    let mf = |k:&str| body.get(k).and_then(|v| v.as_str()).map(|x| x.trim().to_string()).filter(|x| !x.is_empty());
    let mbd = mf("birth_date").and_then(|d| chrono::NaiveDate::parse_from_str(&d, "%Y-%m-%d").ok());
    let row = sqlx::query!(
        "INSERT INTO master.users (email, username, phone, password_hash, subscription_status, parent_user_id, member_role, birth_date, gender, occupation, religion, address, emergency_contact) VALUES ($1,$2,$3,$4,'family',$5,$6,$7,$8,$9,$10,$11,$12) RETURNING id",
        em, username, phone, hash, parent_id, role,
        mbd, mf("gender"), mf("occupation"), mf("religion"), mf("address"), mf("emergency_contact")).fetch_one(&s.pool).await;
    let Ok(u) = row else { return Json(serde_json::json!({"ok":false,"error":"gagal membuat user anggota"})); };
    let _ = sqlx::query!(
        "INSERT INTO master.user_profiles (user_id, profile_name, age_group, pin_security, linked_user_id) VALUES ($1,$2,$3,$4,$5)",
        parent_id, name, role, pin, u.id).execute(&s.pool).await;
    Json(serde_json::json!({"ok":true,"user_id":u.id,"username":username,"generated_password":if body.get("password").and_then(|v|v.as_str()).unwrap_or("").len()>=4 {serde_json::Value::Null}else{serde_json::json!(pass)}}))
}
// POST /api/family/link {profile_id, user_id|null} — tautkan/lepas tautan profile ke user.
// user_id boleh: akun induk itu sendiri, atau users row dengan parent_user_id = pemilik profil.
async fn family_link(axum::extract::State(s): axum::extract::State<Arc<AppState>>, axum::extract::Json(body): axum::extract::Json<serde_json::Value>) -> Json<serde_json::Value> {
    let pid: i32 = body.get("profile_id").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
    let target: Option<i32> = body.get("user_id").and_then(|v| if v.is_null() { Some(None) } else { v.as_i64().map(|x| Some(x as i32)) }).flatten();
    let prof = sqlx::query!("SELECT id, user_id FROM master.user_profiles WHERE id=$1", pid).fetch_optional(&s.pool).await.unwrap_or(None);
    let Some(p) = prof else { return Json(serde_json::json!({"ok":false,"error":"profil tidak ditemukan"})); };
    if let Some(uid) = target {
        let ok = sqlx::query!("SELECT EXISTS(SELECT 1 FROM master.users WHERE id=$1 AND (id=$2 OR parent_user_id=$2)) AS \"e!\"", uid, p.user_id).fetch_one(&s.pool).await.map(|r| r.e).unwrap_or(false);
        if !ok { return Json(serde_json::json!({"ok":false,"error":"user bukan anggota keluarga ini"})); }
    }
    let r = sqlx::query!("UPDATE master.user_profiles SET linked_user_id=$2 WHERE id=$1", pid, target).execute(&s.pool).await;
    match r { Ok(_) => Json(serde_json::json!({"ok":true})), Err(e) => Json(serde_json::json!({"ok":false,"error":e.to_string()})) }
}

// GET /api/family/overview?user_id= — ringkasan manajemen keluarga: anggota, keuangan bulan ini,
// obat jatuh tempo hari ini, kegiatan mendatang, tugas pending.
async fn family_overview(axum::extract::State(s): axum::extract::State<Arc<AppState>>, axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String,String>>) -> Json<serde_json::Value> {
    let uid: i32 = q.get("user_id").and_then(|v| v.parse().ok()).unwrap_or(0);
    if uid == 0 { return Json(serde_json::json!({"ok":false,"error":"user_id wajib"})); }
    let uids = family_user_ids(&s.pool, uid).await;
    let pids: Vec<i32> = sqlx::query_scalar!("SELECT id FROM master.user_profiles WHERE user_id = ANY($1)", &uids).fetch_all(&s.pool).await.unwrap_or_default();
    let members = (uids.len() - 1) as i64;
    let fin = sqlx::query!(
        "SELECT COALESCE(SUM(amount) FILTER (WHERE transaction_type='income'),0)::float8 AS income, COALESCE(SUM(amount) FILTER (WHERE transaction_type IN ('expense','bill','receipt')),0)::float8 AS expense FROM user_data.transactions WHERE user_id = ANY($1) AND transaction_date >= date_trunc('month', now())",
        &uids).fetch_optional(&s.pool).await.ok().flatten();
    let (fin_in, fin_out) = fin.map(|r| (r.income.unwrap_or(0.0), r.expense.unwrap_or(0.0))).unwrap_or((0.0, 0.0));
    let meds = if pids.is_empty() { (0i64,0i64) } else {
        sqlx::query!(
            "SELECT count(*) FILTER (WHERE status='scheduled')::bigint AS due, count(*) FILTER (WHERE status='taken')::bigint AS taken FROM user_data.medication_logs WHERE scheduled_time::date=current_date AND profile_id = ANY($1)",
            &pids).fetch_one(&s.pool).await.map(|r| (r.due.unwrap_or(0), r.taken.unwrap_or(0))).unwrap_or((0,0))
    };
    let events = sqlx::query!(
        "SELECT id, title, event_type, event_date::text AS \"d!\", COALESCE(cost,0)::float8 AS \"c!\", status, location FROM user_data.family_events WHERE user_id = ANY($1) AND event_date >= current_date ORDER BY event_date LIMIT 6", &uids)
        .fetch_all(&s.pool).await.unwrap_or_default().iter()
        .map(|r| serde_json::json!({"id":r.id,"title":r.title,"type":r.event_type,"date":r.d,"cost":r.c,"status":r.status,"location":r.location})).collect::<Vec<_>>();
    let tasks = if pids.is_empty() { 0i64 } else {
        sqlx::query_scalar!("SELECT count(*)::bigint FROM user_data.todo_tasks WHERE profile_id = ANY($1) AND is_completed=false", &pids).fetch_one(&s.pool).await.ok().flatten().unwrap_or(0)
    };
    Json(serde_json::json!({"ok":true,"profiles":pids.len(),"member_users":members,
        "finance_month":{"income":fin_in,"expense":fin_out,"balance":fin_in-fin_out},
        "meds_today":{"due":meds.0,"taken":meds.1},"tasks_pending":tasks,"upcoming_events":events}))
}

// Semua user_id dalam satu keluarga: root + seluruh keturunan (kakek→ortua→anak→cucu), rekursif.
async fn family_user_ids(pool: &sqlx::PgPool, root: i32) -> Vec<i32> {
    sqlx::query_scalar::<_, i32>(
        "WITH RECURSIVE t AS (SELECT id FROM master.users WHERE id=$1 \
         UNION ALL SELECT u.id FROM master.users u JOIN t ON u.parent_user_id=t.id) SELECT id FROM t")
        .bind(root).fetch_all(pool).await.unwrap_or_else(|_| vec![root])
}

// GET /api/family/finance_tree?user_id= — arus kas per node anggota keluarga bulan ini.
// Node = users row; mencakup tx level-akun node tsb + tx semua profil yang dikelolanya.
async fn family_finance_tree(axum::extract::State(s): axum::extract::State<Arc<AppState>>, axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String,String>>) -> Json<serde_json::Value> {
    let uid: i32 = q.get("user_id").and_then(|v| v.parse().ok()).unwrap_or(0);
    let uids = family_user_ids(&s.pool, uid).await;
    let rows = sqlx::query_as::<_, (i32,f64,f64,i64)>(
        "SELECT u.id,
           COALESCE(SUM(t.amount) FILTER (WHERE t.transaction_type='income'),0)::float8,
           COALESCE(SUM(t.amount) FILTER (WHERE t.transaction_type<>'income'),0)::float8,
           COUNT(t.id)::bigint
         FROM master.users u
         LEFT JOIN user_data.transactions t ON t.transaction_date >= date_trunc('month', now())
           AND ((t.user_id=u.id AND t.profile_id IS NULL)
                OR t.profile_id IN (SELECT id FROM master.user_profiles p WHERE p.user_id=u.id))
         WHERE u.id = ANY($1) GROUP BY u.id ORDER BY u.id"
    ).bind(&uids).fetch_all(&s.pool).await.unwrap_or_default();
    let nodes: Vec<_> = rows.iter().map(|(id,i,e,c)| serde_json::json!({
        "user_id":id,"income":i,"expense":e,"balance":i-e,"count":c})).collect();
    Json(serde_json::json!({"ok":true,"user_id":uid,"nodes":nodes}))
}

// GET /api/family/members?user_id= — semua keturunan (multi-generasi) + profil masing-masing
async fn family_members(axum::extract::State(s): axum::extract::State<Arc<AppState>>, axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String,String>>) -> Json<serde_json::Value> {
    let uid: i32 = q.get("user_id").and_then(|v| v.parse().ok()).unwrap_or(0);
    let rows = sqlx::query!(
        "WITH RECURSIVE t AS ( \
           SELECT id, username, email, member_role, phone, parent_user_id, 1 AS depth FROM master.users WHERE parent_user_id=$1 \
           UNION ALL \
           SELECT u.id, u.username, u.email, u.member_role, u.phone, u.parent_user_id, t.depth+1 \
           FROM master.users u JOIN t ON u.parent_user_id=t.id) \
         SELECT id, username, email, member_role, phone, parent_user_id, depth FROM t ORDER BY depth, id", uid)
        .fetch_all(&s.pool).await.unwrap_or_default();
    let uids: Vec<i32> = rows.iter().filter_map(|r| r.id).collect();
    let profs = if uids.is_empty() { vec![] } else {
        sqlx::query!("SELECT id, user_id, profile_name, age_group, linked_user_id FROM master.user_profiles WHERE user_id = ANY($1) ORDER BY id", &uids)
            .fetch_all(&s.pool).await.unwrap_or_default()
    };
    let v: Vec<_> = rows.iter().map(|r| serde_json::json!({
        "id":r.id,"username":r.username,"email":r.email,"member_role":r.member_role,"phone":r.phone,
        "parent_user_id":r.parent_user_id,"depth":r.depth,
        "profiles":profs.iter().filter(|p| p.user_id==r.id).map(|p| serde_json::json!({"id":p.id,"profile_name":p.profile_name,"age_group":p.age_group,"linked_user_id":p.linked_user_id})).collect::<Vec<_>>()
    })).collect();
    Json(serde_json::json!({"ok":true,"members":v}))
}

// ===================== CLIENT APP ENDPOINTS =====================

// POST /api/profile/pin — verifikasi PIN ganti profil (alur_apps.md §4)
async fn verify_pin(axum::extract::State(s): axum::extract::State<Arc<AppState>>, axum::extract::Json(body): axum::extract::Json<serde_json::Value>) -> Json<serde_json::Value> {
    let pid: i32 = body.get("profile_id").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
    let pin = body.get("pin").and_then(|v| v.as_str()).unwrap_or("");
    let row = sqlx::query!("SELECT pin_security FROM master.user_profiles WHERE id=$1", pid).fetch_optional(&s.pool).await.unwrap();
    match row {
        Some(r) => {
            let stored = r.pin_security.unwrap_or_default();
            if stored.is_empty() || stored == pin { Json(serde_json::json!({"ok":true})) }
            else { Json(serde_json::json!({"ok":false,"error":"PIN salah"})) }
        }
        None => Json(serde_json::json!({"ok":false,"error":"profil tidak ditemukan"})),
    }
}

// POST /api/sos — tombol darurat lansia: catat alert + kembalikan payload WhatsApp
async fn sos(axum::extract::State(s): axum::extract::State<Arc<AppState>>, axum::extract::Json(body): axum::extract::Json<serde_json::Value>) -> Json<serde_json::Value> {
    let pid = body.get("profile_id").and_then(|v| v.as_i64()).map(|x| x as i32);
    let lat = body.get("lat").and_then(|v| v.as_f64());
    let lon = body.get("lon").and_then(|v| v.as_f64());
    let note = body.get("note").and_then(|v| v.as_str()).unwrap_or("");
    let pname = match pid {
        Some(p) => sqlx::query_scalar!("SELECT profile_name FROM master.user_profiles WHERE id=$1", p).fetch_optional(&s.pool).await.unwrap().unwrap_or_else(|| "Pengguna".into()),
        None => "Pengguna".into(),
    };
    let msg = format!("🚨 SOS! {} butuh bantuan darurat.{} Lokasi: {},{}. {}", pname,
        if note.is_empty(){String::new()}else{format!(" Catatan: {}.",note)},
        lat.map(|v|v.to_string()).unwrap_or("?".into()), lon.map(|v|v.to_string()).unwrap_or("?".into()),
        "Segera hubungi!");
    let wa = format!("https://wa.me/?text={}", urlencoding(&msg));
    let _ = sqlx::query!("INSERT INTO master.notify_issue (title, message, level) VALUES ('SOS Darurat',$1,'err')",
        format!("{} — {}", pname, note)).execute(&s.pool).await;
    Json(serde_json::json!({"ok":true,"message":msg,"whatsapp_url":wa}))
}
fn urlencoding(s:&str)->String{ s.chars().map(|c| if c.is_ascii_alphanumeric()||"-_.~".contains(c){c.to_string()}else{format!("%{:02X}",c as u32)}).collect() }

// POST /api/scam/check — deteksi pesan penipuan (feature.md anti-scam)
async fn scam_check(axum::extract::Json(body): axum::extract::Json<serde_json::Value>) -> Json<serde_json::Value> {
    let text = body.get("text").or_else(|| body.get("message")).and_then(|v| v.as_str()).unwrap_or("").to_lowercase();
    let keywords = ["undian","menang","hadiah","transfer dulu","klik link","rekening panitia","biaya admin","dana darurat","rekening tujuan","kamu terpilih","promo spesial","jurus","spoof","menangkan","otp","verifikasi akun","rekening tujuan"];
    let hits: Vec<&str> = keywords.iter().cloned().filter(|k| text.contains(k)).collect();
    let score = (hits.len()*25).min(100);
    let verdict = if score>=75 {"hampir pasti penipuan"} else if score>=50 {"sangat mencurigakan"} else if score>=25 {"perlu diwaspadai"} else {"tidak terdeteksi sebagai penipuan"};
    Json(serde_json::json!({"ok":true,"score":score,"verdict":verdict,"matched":hits}))
}

// GET /api/bills/detect?user_id=N — deteksi tagihan berulang (feature.md auto-bill)
async fn bills_detect(axum::extract::State(s): axum::extract::State<Arc<AppState>>, axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String,String>>) -> Json<serde_json::Value> {
    let uid: i32 = q.get("user_id").and_then(|v| v.parse().ok()).unwrap_or(0);
    // Tagihan tetap: merchant dengan >1 transaksi, plus semua transaksi bertipe 'bill'
    let recurring = sqlx::query!(
        "SELECT merchant_name, AVG(amount) AS avg_amount, COUNT(*) AS occurrences, MIN(transaction_date) AS first_seen, MAX(transaction_date) AS last_seen \
         FROM user_data.transactions WHERE user_id=$1 AND transaction_type IN ('bill','expense','subscription') AND merchant_name IS NOT NULL \
         GROUP BY merchant_name HAVING COUNT(*)>=2 ORDER BY occurrences DESC", uid)
        .fetch_all(&s.pool).await.unwrap_or_default();
    let bills = sqlx::query!(
        "SELECT DISTINCT ON (merchant_name) merchant_name, amount, transaction_date \
         FROM user_data.transactions WHERE user_id=$1 AND transaction_type='bill' AND merchant_name IS NOT NULL \
         ORDER BY merchant_name, transaction_date DESC", uid)
        .fetch_all(&s.pool).await.unwrap_or_default();
    let mut v: Vec<serde_json::Value> = recurring.iter().map(|r| serde_json::json!({
        "merchant":r.merchant_name,"amount":bd(r.avg_amount),"occurrences":r.occurrences.unwrap_or(0),
        "first":r.first_seen.map(|d|d.to_string()).unwrap_or_default(),"last":r.last_seen.map(|d|d.to_string()).unwrap_or_default(),
        "suggest_reminder": true, "kind":"recurring"
    })).collect();
    let known: std::collections::HashSet<String> = recurring.iter().filter_map(|r| r.merchant_name.clone()).collect();
    for b in bills {
        if let Some(m)=&b.merchant_name {
            if known.contains(m) { continue; }
            let days = (chrono::Utc::now().date_naive() - b.transaction_date.date()).num_days();
            v.push(serde_json::json!({
                "merchant":m,"amount":bd(Some(b.amount)),"occurrences":1,
                "first":b.transaction_date.to_string(),
                "last":b.transaction_date.to_string(),
                "suggest_reminder": days>=25, "kind":"bill", "days_since":days
            }));
        }
    }
    Json(serde_json::json!(v))
}

// GET /api/export/finance?user_id=N — ekspor CSV untuk pajak/reimburse (feature.md)
async fn export_finance(axum::extract::State(s): axum::extract::State<Arc<AppState>>, axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String,String>>) -> axum::response::Response {
    let uid: i32 = q.get("user_id").and_then(|v| v.parse().ok()).unwrap_or(0);
    let rows = sqlx::query!("SELECT transaction_date, transaction_type, category, merchant_name, amount, description FROM user_data.transactions WHERE user_id=$1 ORDER BY transaction_date DESC", uid)
        .fetch_all(&s.pool).await.unwrap_or_default();
    let mut csv = String::from("date,type,category,merchant,amount,description\n");
    for r in rows {
        csv.push_str(&format!("{},{},{},{},{},\"{}\"\n",
            r.transaction_date.to_string(),
            r.transaction_type, r.category.unwrap_or_default(), r.merchant_name.unwrap_or_default(),
            bd(Some(r.amount)), r.description.unwrap_or_default().replace('"',"'")));
    }
    axum::response::Response::builder()
        .header("content-type","text/csv; charset=utf-8")
        .header("content-disposition","attachment; filename=\"kita-finance.csv\"")
        .body(csv.into()).unwrap()
}

// GET /api/summary/child?profile_id=N&date=YYYY-MM-DD — ringkasan harian anak (feature.md family dashboard)
async fn child_summary(axum::extract::State(s): axum::extract::State<Arc<AppState>>, axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String,String>>) -> Json<serde_json::Value> {
    let pid: i32 = q.get("profile_id").and_then(|v| v.parse().ok()).unwrap_or(0);
    let date = q.get("date").and_then(|d| chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").ok()).unwrap_or_else(|| chrono::Utc::now().date_naive());
    let tasks = sqlx::query!("SELECT COUNT(*) AS total, COUNT(*) FILTER (WHERE is_completed) AS done FROM user_data.child_schedules WHERE profile_id=$1", pid)
        .fetch_one(&s.pool).await.unwrap();
    let todos = sqlx::query!("SELECT COUNT(*) AS total, COUNT(*) FILTER (WHERE is_completed) AS done FROM user_data.todo_tasks WHERE profile_id=$1 AND (due_date::date = $2::date OR due_date IS NULL)", pid, date)
        .fetch_one(&s.pool).await.unwrap();
    let points = (tasks.done.unwrap_or(0) + todos.done.unwrap_or(0)) * 50;
    let meds = sqlx::query!("SELECT COUNT(*) AS total, COUNT(*) FILTER (WHERE status='taken') AS taken FROM user_data.medication_logs WHERE profile_id=$1 AND scheduled_time::date=$2::date", pid, date)
        .fetch_one(&s.pool).await.unwrap();
    Json(serde_json::json!({
        "schedule_total":tasks.total,"schedule_done":tasks.done,
        "todo_total":todos.total,"todo_done":todos.done,
        "points":points,
        "meds_total":meds.total,"meds_taken":meds.taken
    }))
}

// GET /api/usage?user_id=N — freemium limit: 20 scan/bulan (plan.md §6)
async fn usage(axum::extract::State(s): axum::extract::State<Arc<AppState>>, axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String,String>>) -> Json<serde_json::Value> {
    let uid: i32 = q.get("user_id").and_then(|v| v.parse().ok()).unwrap_or(0);
    let scans: i64 = sqlx::query_scalar!("SELECT COUNT(*) FROM user_data.transactions WHERE user_id=$1 AND (raw_ocr_text IS NOT NULL OR image_url IS NOT NULL) AND transaction_date >= date_trunc('month',NOW())", uid).fetch_one(&s.pool).await.unwrap_or(Some(0)).unwrap_or(0);
    Json(serde_json::json!({"scans_this_month":scans,"limit":20,"remaining":(20-scans).max(0),"plan":"freemium"}))
}

// POST /api/upload — simpan gambar struk (body bytes, ?name= & content-type header)
async fn upload(axum::extract::State(_s): axum::extract::State<Arc<AppState>>, axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String,String>>, body: axum::body::Bytes) -> Json<serde_json::Value> {
    let name = q.get("name").cloned().unwrap_or_else(|| format!("upload-{}.bin", chrono::Utc::now().timestamp()));
    let safe: String = name.chars().map(|c| if c.is_ascii_alphanumeric()||"-_.".contains(c){c}else{'_'}).collect();
    let dir = std::path::Path::new("backend/static/uploads");
    let _ = std::fs::create_dir_all(dir);
    let path = dir.join(&safe);
    match std::fs::write(&path, &body) {
        Ok(_) => Json(serde_json::json!({"ok":true,"url":format!("/uploads/{}",safe),"size":body.len()})),
        Err(e) => Json(serde_json::json!({"ok":false,"error":e.to_string()})),
    }
}
async fn serve_upload(axum::extract::Path(file): axum::extract::Path<String>) -> axum::response::Response {
    let safe = file.chars().filter(|c| c.is_ascii_alphanumeric()||"-_.".contains(*c)).collect::<String>();
    let path = format!("backend/static/uploads/{}", safe);
    match std::fs::read(&path) {
        Ok(bytes) => {
            let ct = if safe.ends_with(".png"){"image/png"}else if safe.ends_with(".webp"){"image/webp"}else{"application/octet-stream"};
            axum::response::Response::builder().header("content-type",ct).body(bytes.into()).unwrap()
        }
        Err(_) => axum::response::Response::builder().status(404).body("not found".into()).unwrap(),
    }
}
