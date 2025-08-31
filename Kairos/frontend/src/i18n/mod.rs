use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use kairos_common::Language;

pub fn language_code(lang: &Language) -> &'static str {
    match lang {
        Language::Spanish => "es",
        Language::Portuguese => "pt",
        Language::English => "en",
        Language::French => "fr",
        Language::German => "de",
        Language::Italian => "it",
        Language::Russian => "ru",
        Language::Chinese => "zh",
        Language::Japanese => "ja",
        Language::Korean => "ko",
    }
}

pub fn language_name(lang: &Language) -> &'static str {
    match lang {
        Language::Spanish => "Español",
        Language::Portuguese => "Português",
        Language::English => "English",
        Language::French => "Français",
        Language::German => "Deutsch",
        Language::Italian => "Italiano",
        Language::Russian => "Русский",
        Language::Chinese => "中文",
        Language::Japanese => "日本語",
        Language::Korean => "한국어",
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Translations {
    pub language: Language,
    pub messages: HashMap<String, String>,
}

impl Translations {
    pub fn new(language: Language) -> Self {
        Self {
            language,
            messages: HashMap::new(),
        }
    }

    pub fn add(&mut self, key: &str, value: &str) {
        self.messages.insert(key.to_string(), value.to_string());
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.messages.get(key).map(|s| s.as_str())
    }
}

pub mod translations {
    use super::*;
    use once_cell::sync::Lazy;
    use std::sync::Mutex;

    static TRANSLATIONS: Lazy<Mutex<HashMap<Language, Translations>>> = Lazy::new(|| {
        let mut map = HashMap::new();
        
        // Español
        let mut es = Translations::new(Language::Spanish);
        es.add("app.title", "Kairos - Trazabilidad Agrícola");
        es.add("dashboard.producer", "Dashboard Productor");
        es.add("dashboard.consumer", "Dashboard Consumidor");
        es.add("dashboard.transporter", "Dashboard Transportista");
        es.add("auth.login", "Iniciar Sesión");
        es.add("auth.register", "Registrarse");
        es.add("auth.email", "Correo Electrónico");
        es.add("auth.password", "Contraseña");
        es.add("auth.full_name", "Nombre Completo");
        es.add("auth.farm_name", "Nombre de la Finca");
        es.add("auth.phone", "Teléfono");
        es.add("lots.create", "Crear Lote");
        es.add("lots.list", "Lista de Lotes");
        es.add("lots.product_name", "Nombre del Producto");
        es.add("lots.crop_type", "Tipo de Cultivo");
        es.add("lots.estimated_quantity", "Cantidad Estimada");
        es.add("lots.unit_of_measure", "Unidad de Medida");
        es.add("lots.estimated_harvest_date", "Fecha Estimada de Cosecha");
        es.add("lots.code", "Código");
        es.add("lots.product", "Producto");
        es.add("lots.status", "Estado");
        es.add("lots.estimated_harvest", "Cosecha Est.");
        es.add("lots.title", "Mis Lotes");
        es.add("common.summary", "Resumen");
        es.add("table.actions", "Acciones");
        es.add("common.total", "Total");
        es.add("filters.clear", "Limpiar");
        es.add("reports.title", "Reportes");
        es.add("purchases.new", "Nueva Compra");
        es.add("purchases.mine", "Mis Compras");
        es.add("shipments.mine", "Mis Envíos");
        es.add("events.title", "Eventos");
        es.add("events.recent", "Recientes");
        es.add("actions.refresh", "Refrescar");
        es.add("actions.view", "Ver");
        es.add("actions.edit", "Editar");
        es.add("actions.delete", "Borrar");
        es.add("filters.search_products", "Buscar por producto");
        es.add("filters.search_purchases", "Buscar compras");
        es.add("filters.search_shipments", "Buscar envíos");
        es.add("filters.all_status", "Todos los estados");
        es.add("empty.lots.title", "Sin lotes");
        es.add("empty.lots.subtitle", "Crea tu primer lote para comenzar");
        es.add("empty.purchases.title", "Sin compras");
        es.add("empty.purchases.subtitle", "Aún no realizaste compras");
        es.add("empty.shipments.title", "Sin envíos");
        es.add("empty.shipments.subtitle", "No tienes órdenes asignadas");
        es.add("status.Registered", "Registrado");
        es.add("status.InProgress", "En curso");
        es.add("status.Harvested", "Cosechado");
        es.add("status.Completed", "Completado");
        es.add("status.Cancelled", "Cancelado");
        // Auth y login
        es.add("auth.login_title", "Iniciar sesión");
        es.add("auth.login_subtitle", "Ingresa tus credenciales para acceder");

        es.add("auth.role_producer", "Productor");
        es.add("auth.role_consumer", "Consumidor");
        es.add("auth.role_transporter", "Transportista");
        es.add("auth.role_admin", "Admin");
        es.add("auth.logging_in", "Ingresando...");
        es.add("auth.login_button", "Entrar");
        es.add("auth.forgot_password", "¿Olvidaste tu contraseña?");
        es.add("auth.no_account", "¿No tienes cuenta?");
        es.add("auth.create_account", "Crear cuenta");
        es.add("auth.login_success", "Inicio de sesión exitoso");
        es.add("auth.login_success_redirect", "Inicio de sesión exitoso. Redirigiendo al dashboard...");
        es.add("auth.logout", "Cerrar sesión");
        // Registro específico
        es.add("auth.register_title", "Registro");
        es.add("auth.register_subtitle", "Selecciona tu rol y completa tus datos");
        es.add("auth.role", "Rol");
        es.add("auth.producer", "Productor");
        es.add("auth.consumer", "Consumidor");
        es.add("auth.transporter", "Transportista");
        es.add("auth.farm_name_optional", "Nombre de la Finca (opcional)");
        es.add("auth.phone_optional", "Teléfono (opcional)");
        es.add("auth.registering", "Registrando...");
        es.add("auth.register_button", "Registrarme");
        es.add("auth.register_success", "¡Registro exitoso!");
        es.add("errors.register_error", "Error de registro");
        // Modales y acciones comunes
        es.add("common.cancel", "Cancelar");
        es.add("common.save", "Guardar");
        es.add("common.create", "Crear");
        es.add("common.loading", "Cargando...");
        es.add("common.confirm", "Confirmar");
        es.add("common.product", "Producto");
        es.add("common.quantity", "Cantidad");
        es.add("common.unit", "Unidad");
        es.add("common.status", "Estado");
        es.add("modals.create_lot", "Crear Lote");
        es.add("modals.edit_lot", "Editar Lote");
        es.add("modals.delete_lot", "Eliminar Lote");
        es.add("common.delete_confirm", "¿Confirmas que deseas eliminar este elemento? Esta acción no se puede deshacer.");
        es.add("common.unit_kg", "kg");
        es.add("common.unit_tn", "tn");
        es.add("common.unit_qq", "qq");
        es.add("common.per_page", "por página");
        // Fechas y formatos
        es.add("formats.date_harvest", "Fecha estimada de cosecha");
        es.add("formats.date_harvest_iso", "Fecha estimada de cosecha (ISO)");
        es.add("formats.date_harvest_short", "Fecha estimada de cosecha (YYYY-MM-DD)");
        es.add("formats.placeholder_date_iso", "2025-12-31T00:00:00Z");
        es.add("formats.placeholder_date_short", "2025-12-31");
        // Errores y validaciones
        es.add("errors.parse_error", "Error de parseo");
        es.add("errors.network_error", "Error de red");
        es.add("errors.unknown_error", "Error desconocido");
        es.add("errors.login_error", "Error de inicio de sesión");
        es.add("errors.response_error", "Error parseando respuesta");
        // Toasts y notificaciones
        es.add("toasts.lot_created", "Lote creado");
        es.add("toasts.lot_updated", "Lote actualizado");
        es.add("toasts.lot_deleted", "Lote eliminado");
        es.add("toasts.filters_applied", "Filtros aplicados");
        // Reportes y navegación
        es.add("nav.reports", "Reportes");
        es.add("nav.events", "Eventos");
        es.add("nav.upcoming", "Próximamente");
        es.add("reports.kpis", "KPIs");
        es.add("reports.productive_indicators", "Próximamente: indicadores productivos.");
        // Validaciones
        es.add("validation.required", "{field} es obligatorio");
        es.add("validation.min_length", "{field} debe tener al menos {min} caracteres");
        es.add("validation.max_length", "{field} no puede tener más de {max} caracteres");
        es.add("validation.email", "{field} debe ser un email válido");
        es.add("validation.numeric", "{field} debe ser un número válido");
        es.add("validation.min_value", "{field} debe ser mayor o igual a {min}");
        es.add("validation.max_value", "{field} debe ser menor o igual a {max}");
        es.add("validation.date_format", "{field} debe tener un formato de fecha válido");
        es.add("validation.one_of", "{field} debe ser uno de: {options}");
        // Nombres de campos
        es.add("fields.email", "Email");
        es.add("fields.password", "Contraseña");
        es.add("fields.full_name", "Nombre completo");
        es.add("fields.farm_name", "Nombre de la finca");
        es.add("fields.phone", "Teléfono");
        es.add("fields.product_name", "Nombre del producto");
        es.add("fields.quantity", "Cantidad");
        es.add("fields.unit", "Unidad");
        es.add("fields.estimated_harvest_date", "Fecha estimada de cosecha");
        // Blockchain
        es.add("blockchain.title", "Blockchain");
        es.add("blockchain.wallet", "Wallet");
        es.add("blockchain.nfts", "NFTs");
        es.add("blockchain.transactions", "Transacciones");
        es.add("blockchain.status", "Estado");
        es.add("blockchain.ready", "Listo");
        es.add("blockchain.connect_wallet", "Conectar Wallet");
        es.add("blockchain.network_status", "Estado de Red");
        es.add("blockchain.wallet_subtitle", "Conecta tu wallet de Solana");
        es.add("blockchain.nfts_subtitle", "Gestiona tus NFTs agrícolas");
        es.add("blockchain.transactions_subtitle", "Historial de transacciones");
        es.add("blockchain.actions", "Acciones");
        es.add("blockchain.actions_subtitle", "Herramientas adicionales");
        es.add("blockchain.view_nfts", "Ver NFTs");
        es.add("blockchain.view_transactions", "Ver Transacciones");
        es.add("blockchain.manage_wallet", "Gestionar Wallet");
        es.add("blockchain.settings", "Configuración");
        es.add("blockchain.back", "Volver");
        es.add("blockchain.wallet_connection", "Conexión de Wallet");
        es.add("blockchain.wallet_description", "Conecta y gestiona tu wallet de Solana para interactuar con la blockchain");
        es.add("blockchain.create_nft", "Crear NFT");
        es.add("blockchain.no_nfts", "Sin NFTs");
        es.add("blockchain.no_nfts_description", "Aún no has creado ningún NFT agrícola");
        es.add("blockchain.create_first_nft", "Crear primer NFT");
        es.add("blockchain.no_transactions", "Sin transacciones");
        es.add("blockchain.no_transactions_description", "No hay transacciones registradas aún");
        es.add("blockchain.harvested", "Cosechado");
        es.add("blockchain.select_lot", "Selecciona un lote cosechado");
        es.add("blockchain.no_harvested_lots", "No tienes lotes cosechados disponibles para crear NFTs");
        es.add("blockchain.status.pending", "Pendiente");
        es.add("blockchain.status.processing", "Procesando");
        es.add("blockchain.status.confirmed", "Confirmado");
        es.add("blockchain.status.failed", "Fallido");
        es.add("blockchain.view_explorer", "Ver en Explorer");
        es.add("blockchain.recent_transactions", "Transacciones Recientes");
        es.add("blockchain.nft.view_details", "Ver Detalles");
        es.add("blockchain.nft.verify_authenticity", "Verificar Autenticidad");
        es.add("blockchain.nft.blockchain_explorer", "Explorer Blockchain");
        es.add("blockchain.nft.events_count", "Eventos Registrados");
        es.add("blockchain.wallet_connected", "Wallet Conectada");
        es.add("blockchain.wallet_disconnected", "Wallet Desconectada");
        es.add("blockchain.connect_wallet_short", "Conectar Wallet");
        es.add("blockchain.balance", "Balance");
        es.add("blockchain.nft.created_at", "Creado");
        es.add("blockchain.nft.producer", "Productor");
        es.add("blockchain.nft.loading", "Cargando NFTs...");
        es.add("blockchain.nft.no_nfts_found", "No se encontraron NFTs");
        es.add("blockchain.nft.error_loading", "Error al cargar NFTs");
        es.add("blockchain.nft.details_modal.title", "Detalles del NFT");
        es.add("blockchain.nft.details_modal.blockchain_info", "Información Blockchain");
        es.add("blockchain.nft.details_modal.metadata_info", "Información de Metadata");
        es.add("blockchain.harvested", "Cosechado");
        map.insert(Language::Spanish, es);

        // Português
        let mut pt = Translations::new(Language::Portuguese);
        pt.add("app.title", "Kairos - Rastreabilidade Agrícola");
        pt.add("dashboard.producer", "Painel do Produtor");
        pt.add("dashboard.consumer", "Painel do Consumidor");
        pt.add("dashboard.transporter", "Painel do Transportador");
        pt.add("auth.login", "Entrar");
        pt.add("auth.register", "Registrar");
        pt.add("auth.email", "E-mail");
        pt.add("auth.password", "Senha");
        pt.add("auth.full_name", "Nome Completo");
        pt.add("auth.farm_name", "Nome da Fazenda");
        pt.add("auth.phone", "Telefone");
        pt.add("lots.create", "Criar Lote");
        pt.add("lots.list", "Lista de Lotes");
        pt.add("lots.product_name", "Nome do Produto");
        pt.add("lots.crop_type", "Tipo de Cultura");
        pt.add("lots.estimated_quantity", "Quantidade Estimada");
        pt.add("lots.unit_of_measure", "Unidade de Medida");
        pt.add("lots.estimated_harvest_date", "Data Estimada de Colheita");
        pt.add("lots.code", "Código");
        pt.add("lots.product", "Produto");
        pt.add("lots.status", "Status");
        pt.add("lots.estimated_harvest", "Colheita Est.");
        pt.add("lots.title", "Meus Lotes");
        pt.add("common.summary", "Resumo");
        pt.add("table.actions", "Ações");
        pt.add("common.total", "Total");
        pt.add("filters.clear", "Limpar");
        pt.add("reports.title", "Relatórios");
        pt.add("purchases.new", "Nova Compra");
        pt.add("purchases.mine", "Minhas Compras");
        pt.add("shipments.mine", "Meus Envios");
        pt.add("events.title", "Eventos");
        pt.add("events.recent", "Recentes");
        pt.add("actions.refresh", "Atualizar");
        pt.add("actions.view", "Ver");
        pt.add("actions.edit", "Editar");
        pt.add("actions.delete", "Excluir");
        pt.add("filters.search_products", "Buscar por produto");
        pt.add("filters.search_purchases", "Buscar compras");
        pt.add("filters.search_shipments", "Buscar envios");
        pt.add("filters.all_status", "Todos os estados");
        pt.add("empty.lots.title", "Sem lotes");
        pt.add("empty.lots.subtitle", "Crie seu primeiro lote para começar");
        pt.add("empty.purchases.title", "Sem compras");
        pt.add("empty.purchases.subtitle", "Você ainda não fez compras");
        pt.add("empty.shipments.title", "Sem envios");
        pt.add("empty.shipments.subtitle", "Você não tem ordens atribuídas");
        pt.add("status.Registered", "Registrado");
        pt.add("status.InProgress", "Em andamento");
        pt.add("status.Harvested", "Colhido");
        pt.add("status.Completed", "Concluído");
        pt.add("status.Cancelled", "Cancelado");
        // Auth y login
        pt.add("auth.login_title", "Entrar");
        pt.add("auth.login_subtitle", "Digite suas credenciais para acessar");

        pt.add("auth.role_producer", "Produtor");
        pt.add("auth.role_consumer", "Consumidor");
        pt.add("auth.role_transporter", "Transportador");
        pt.add("auth.role_admin", "Admin");
        pt.add("auth.logging_in", "Entrando...");
        pt.add("auth.login_button", "Entrar");
        pt.add("auth.forgot_password", "Esqueceu sua senha?");
        pt.add("auth.no_account", "Não tem conta?");
        pt.add("auth.create_account", "Criar conta");
        pt.add("auth.login_success", "Login bem-sucedido");
        pt.add("auth.login_success_redirect", "Login bem-sucedido. Redirecionando para o painel...");
        pt.add("auth.logout", "Sair");
        // Registro específico
        pt.add("auth.register_title", "Registro");
        pt.add("auth.register_subtitle", "Selecione seu papel e complete seus dados");
        pt.add("auth.role", "Papel");
        pt.add("auth.producer", "Produtor");
        pt.add("auth.consumer", "Consumidor");
        pt.add("auth.transporter", "Transportador");
        pt.add("auth.farm_name_optional", "Nome da Fazenda (opcional)");
        pt.add("auth.phone_optional", "Telefone (opcional)");
        pt.add("auth.registering", "Registrando...");
        pt.add("auth.register_button", "Registrar");
        pt.add("auth.register_success", "Registro bem-sucedido!");
        pt.add("errors.register_error", "Erro de registro");
        // Modales y acciones comunes
        pt.add("common.cancel", "Cancelar");
        pt.add("common.save", "Salvar");
        pt.add("common.create", "Criar");
        pt.add("common.loading", "Carregando...");
        pt.add("common.confirm", "Confirmar");
        pt.add("common.product", "Produto");
        pt.add("common.quantity", "Quantidade");
        pt.add("common.unit", "Unidade");
        pt.add("common.status", "Status");
        pt.add("modals.create_lot", "Criar Lote");
        pt.add("modals.edit_lot", "Editar Lote");
        pt.add("modals.delete_lot", "Excluir Lote");
        pt.add("common.delete_confirm", "Confirma que deseja excluir este item? Esta ação não pode ser desfeita.");
        pt.add("common.unit_kg", "kg");
        pt.add("common.unit_tn", "tn");
        pt.add("common.unit_qq", "qq");
        pt.add("common.per_page", "por página");
        // Fechas y formatos
        pt.add("formats.date_harvest", "Data estimada de colheita");
        pt.add("formats.date_harvest_iso", "Data estimada de colheita (ISO)");
        pt.add("formats.date_harvest_short", "Data estimada de colheita (AAAA-MM-DD)");
        pt.add("formats.placeholder_date_iso", "2025-12-31T00:00:00Z");
        pt.add("formats.placeholder_date_short", "2025-12-31");
        // Errores y validaciones
        pt.add("errors.parse_error", "Erro de análise");
        pt.add("errors.network_error", "Erro de rede");
        pt.add("errors.unknown_error", "Erro desconhecido");
        pt.add("errors.login_error", "Erro de login");
        pt.add("errors.response_error", "Erro analisando resposta");
        // Toasts y notificaciones
        pt.add("toasts.lot_created", "Lote criado");
        pt.add("toasts.lot_updated", "Lote atualizado");
        pt.add("toasts.lot_deleted", "Lote excluído");
        pt.add("toasts.filters_applied", "Filtros aplicados");
        // Reportes y navegación
        pt.add("nav.reports", "Relatórios");
        pt.add("nav.events", "Eventos");
        pt.add("nav.upcoming", "Em breve");
        pt.add("reports.kpis", "KPIs");
        pt.add("reports.productive_indicators", "Em breve: indicadores produtivos.");
        // Validaciones
        pt.add("validation.required", "{field} é obrigatório");
        pt.add("validation.min_length", "{field} deve ter pelo menos {min} caracteres");
        pt.add("validation.max_length", "{field} não pode ter mais de {max} caracteres");
        pt.add("validation.email", "{field} deve ser um email válido");
        pt.add("validation.numeric", "{field} deve ser um número válido");
        pt.add("validation.min_value", "{field} deve ser maior ou igual a {min}");
        pt.add("validation.max_value", "{field} deve ser menor ou igual a {max}");
        pt.add("validation.date_format", "{field} deve ter um formato de data válido");
        pt.add("validation.one_of", "{field} deve ser um de: {options}");
        // Nombres de campos
        pt.add("fields.email", "Email");
        pt.add("fields.password", "Senha");
        pt.add("fields.full_name", "Nome completo");
        pt.add("fields.farm_name", "Nome da fazenda");
        pt.add("fields.phone", "Telefone");
        pt.add("fields.product_name", "Nome do produto");
        pt.add("fields.quantity", "Quantidade");
        pt.add("fields.unit", "Unidade");
        pt.add("fields.estimated_harvest_date", "Data estimada de colheita");
        map.insert(Language::Portuguese, pt);

        // English
        let mut en = Translations::new(Language::English);
        en.add("app.title", "Kairos - Agricultural Traceability");
        en.add("dashboard.producer", "Producer Dashboard");
        en.add("dashboard.consumer", "Consumer Dashboard");
        en.add("dashboard.transporter", "Transporter Dashboard");
        en.add("auth.login", "Login");
        en.add("auth.register", "Register");
        en.add("auth.email", "Email");
        en.add("auth.password", "Password");
        en.add("auth.full_name", "Full Name");
        en.add("auth.farm_name", "Farm Name");
        en.add("auth.phone", "Phone");
        en.add("lots.create", "Create Lot");
        en.add("lots.list", "Lot List");
        en.add("lots.product_name", "Product Name");
        en.add("lots.crop_type", "Crop Type");
        en.add("lots.estimated_quantity", "Estimated Quantity");
        en.add("lots.unit_of_measure", "Unit of Measure");
        en.add("lots.estimated_harvest_date", "Estimated Harvest Date");
        en.add("lots.code", "Code");
        en.add("lots.product", "Product");
        en.add("lots.status", "Status");
        en.add("lots.estimated_harvest", "Est. Harvest");
        en.add("lots.title", "My Lots");
        en.add("common.summary", "Summary");
        en.add("table.actions", "Actions");
        en.add("common.total", "Total");
        en.add("filters.clear", "Clear");
        en.add("reports.title", "Reports");
        en.add("purchases.new", "New Purchase");
        en.add("purchases.mine", "My Purchases");
        en.add("shipments.mine", "My Shipments");
        en.add("events.title", "Events");
        en.add("events.recent", "Recent");
        en.add("actions.refresh", "Refresh");
        en.add("actions.view", "View");
        en.add("actions.edit", "Edit");
        en.add("actions.delete", "Delete");
        en.add("filters.search_products", "Search products");
        en.add("filters.search_purchases", "Search purchases");
        en.add("filters.search_shipments", "Search shipments");
        en.add("filters.all_status", "All statuses");
        en.add("empty.lots.title", "No lots");
        en.add("empty.lots.subtitle", "Create your first lot to start");
        en.add("empty.purchases.title", "No purchases");
        en.add("empty.purchases.subtitle", "You haven't made purchases yet");
        en.add("empty.shipments.title", "No shipments");
        en.add("empty.shipments.subtitle", "You have no assigned orders");
        en.add("status.Registered", "Registered");
        en.add("status.InProgress", "In progress");
        en.add("status.Harvested", "Harvested");
        en.add("status.Completed", "Completed");
        en.add("status.Cancelled", "Cancelled");
        // Auth and login
        en.add("auth.login_title", "Login");
        en.add("auth.login_subtitle", "Enter your credentials to access");

        en.add("auth.role_producer", "Producer");
        en.add("auth.role_consumer", "Consumer");
        en.add("auth.role_transporter", "Transporter");
        en.add("auth.role_admin", "Admin");
        en.add("auth.logging_in", "Logging in...");
        en.add("auth.login_button", "Login");
        en.add("auth.forgot_password", "Forgot your password?");
        en.add("auth.no_account", "Don't have an account?");
        en.add("auth.create_account", "Create account");
        en.add("auth.login_success", "Login successful");
        en.add("auth.login_success_redirect", "Login successful. Redirecting to dashboard...");
        en.add("auth.logout", "Logout");
        // Register specific
        en.add("auth.register_title", "Register");
        en.add("auth.register_subtitle", "Select your role and complete your data");
        en.add("auth.role", "Role");
        en.add("auth.producer", "Producer");
        en.add("auth.consumer", "Consumer");
        en.add("auth.transporter", "Transporter");
        en.add("auth.farm_name_optional", "Farm Name (optional)");
        en.add("auth.phone_optional", "Phone (optional)");
        en.add("auth.registering", "Registering...");
        en.add("auth.register_button", "Register");
        en.add("auth.register_success", "Registration successful!");
        en.add("errors.register_error", "Registration error");
        // Modals and common actions
        en.add("common.cancel", "Cancel");
        en.add("common.save", "Save");
        en.add("common.create", "Create");
        en.add("common.loading", "Loading...");
        en.add("common.confirm", "Confirm");
        en.add("common.product", "Product");
        en.add("common.quantity", "Quantity");
        en.add("common.unit", "Unit");
        en.add("common.status", "Status");
        en.add("modals.create_lot", "Create Lot");
        en.add("modals.edit_lot", "Edit Lot");
        en.add("modals.delete_lot", "Delete Lot");
        en.add("common.delete_confirm", "Do you confirm you want to delete this item? This action cannot be undone.");
        en.add("common.unit_kg", "kg");
        en.add("common.unit_tn", "tn");
        en.add("common.unit_qq", "qq");
        en.add("common.per_page", "per page");
        // Dates and formats
        en.add("formats.date_harvest", "Estimated harvest date");
        en.add("formats.date_harvest_iso", "Estimated harvest date (ISO)");
        en.add("formats.date_harvest_short", "Estimated harvest date (YYYY-MM-DD)");
        en.add("formats.placeholder_date_iso", "2025-12-31T00:00:00Z");
        en.add("formats.placeholder_date_short", "2025-12-31");
        // Errors and validations
        en.add("errors.parse_error", "Parse error");
        en.add("errors.network_error", "Network error");
        en.add("errors.unknown_error", "Unknown error");
        en.add("errors.login_error", "Login error");
        en.add("errors.response_error", "Error parsing response");
        // Toasts and notifications
        en.add("toasts.lot_created", "Lot created");
        en.add("toasts.lot_updated", "Lot updated");
        en.add("toasts.lot_deleted", "Lot deleted");
        en.add("toasts.filters_applied", "Filters applied");
        // Reports and navigation
        en.add("nav.reports", "Reports");
        en.add("nav.events", "Events");
        en.add("nav.upcoming", "Coming soon");
        en.add("reports.kpis", "KPIs");
        en.add("reports.productive_indicators", "Coming soon: productive indicators.");
        // Validations
        en.add("validation.required", "{field} is required");
        en.add("validation.min_length", "{field} must be at least {min} characters");
        en.add("validation.max_length", "{field} cannot be more than {max} characters");
        en.add("validation.email", "{field} must be a valid email");
        en.add("validation.numeric", "{field} must be a valid number");
        en.add("validation.min_value", "{field} must be greater than or equal to {min}");
        en.add("validation.max_value", "{field} must be less than or equal to {max}");
        en.add("validation.date_format", "{field} must have a valid date format");
        en.add("validation.one_of", "{field} must be one of: {options}");
        // Field names
        en.add("fields.email", "Email");
        en.add("fields.password", "Password");
        en.add("fields.full_name", "Full name");
        en.add("fields.farm_name", "Farm name");
        en.add("fields.phone", "Phone");
        en.add("fields.product_name", "Product name");
        en.add("fields.quantity", "Quantity");
        en.add("fields.unit", "Unit");
        en.add("fields.estimated_harvest_date", "Estimated harvest date");
        // Blockchain
        en.add("blockchain.title", "Blockchain");
        en.add("blockchain.wallet", "Wallet");
        en.add("blockchain.nfts", "NFTs");
        en.add("blockchain.transactions", "Transactions");
        en.add("blockchain.status", "Status");
        en.add("blockchain.ready", "Ready");
        en.add("blockchain.connect_wallet", "Connect Wallet");
        en.add("blockchain.network_status", "Network Status");
        en.add("blockchain.wallet_subtitle", "Connect your Solana wallet");
        en.add("blockchain.nfts_subtitle", "Manage your agricultural NFTs");
        en.add("blockchain.transactions_subtitle", "Transaction history");
        en.add("blockchain.actions", "Actions");
        en.add("blockchain.actions_subtitle", "Additional tools");
        en.add("blockchain.view_nfts", "View NFTs");
        en.add("blockchain.view_transactions", "View Transactions");
        en.add("blockchain.manage_wallet", "Manage Wallet");
        en.add("blockchain.settings", "Settings");
        en.add("blockchain.back", "Back");
        en.add("blockchain.wallet_connection", "Wallet Connection");
        en.add("blockchain.wallet_description", "Connect and manage your Solana wallet to interact with the blockchain");
        en.add("blockchain.create_nft", "Create NFT");
        en.add("blockchain.no_nfts", "No NFTs");
        en.add("blockchain.no_nfts_description", "You haven't created any agricultural NFTs yet");
        en.add("blockchain.create_first_nft", "Create first NFT");
        en.add("blockchain.no_transactions", "No transactions");
        en.add("blockchain.no_transactions_description", "No transactions recorded yet");
        en.add("blockchain.harvested", "Harvested");
        en.add("blockchain.select_lot", "Select a harvested lot");
        en.add("blockchain.no_harvested_lots", "You don't have harvested lots available to create NFTs");
        en.add("blockchain.status.pending", "Pending");
        en.add("blockchain.status.processing", "Processing");
        en.add("blockchain.status.confirmed", "Confirmed");
        en.add("blockchain.status.failed", "Failed");
        en.add("blockchain.view_explorer", "View on Explorer");
        en.add("blockchain.recent_transactions", "Recent Transactions");
        en.add("blockchain.nft.view_details", "View Details");
        en.add("blockchain.nft.verify_authenticity", "Verify Authenticity");
        en.add("blockchain.nft.blockchain_explorer", "Blockchain Explorer");
        en.add("blockchain.nft.events_count", "Events Count");
        en.add("blockchain.nft.created_at", "Created");
        en.add("blockchain.nft.producer", "Producer");
        en.add("blockchain.nft.loading", "Loading NFTs...");
        en.add("blockchain.nft.no_nfts_found", "No NFTs found");
        en.add("blockchain.nft.error_loading", "Error loading NFTs");
        en.add("blockchain.nft.details_modal.title", "NFT Details");
        en.add("blockchain.nft.details_modal.blockchain_info", "Blockchain Information");
        en.add("blockchain.nft.details_modal.metadata_info", "Metadata Information");
        en.add("blockchain.harvested", "Harvested");
        map.insert(Language::English, en);

        // Français
        let mut fr = Translations::new(Language::French);
        fr.add("app.title", "Kairos - Traçabilité Agricole");
        fr.add("dashboard.producer", "Tableau de Bord Producteur");
        fr.add("dashboard.consumer", "Tableau de Bord Consommateur");
        fr.add("dashboard.transporter", "Tableau de Bord Transporteur");
        fr.add("auth.login", "Se connecter");
        fr.add("auth.register", "S'inscrire");
        fr.add("auth.email", "E-mail");
        fr.add("auth.password", "Mot de passe");
        fr.add("auth.full_name", "Nom complet");
        fr.add("auth.farm_name", "Nom de la ferme");
        fr.add("auth.phone", "Téléphone");
        fr.add("lots.create", "Créer Lot");
        fr.add("lots.list", "Liste des Lots");
        fr.add("lots.product_name", "Nom du Produit");
        fr.add("lots.crop_type", "Type de Culture");
        fr.add("lots.estimated_quantity", "Quantité Estimée");
        fr.add("lots.unit_of_measure", "Unité de Mesure");
        fr.add("lots.estimated_harvest_date", "Date Estimée de Récolte");
        fr.add("lots.code", "Code");
        fr.add("lots.product", "Produit");
        fr.add("lots.status", "Statut");
        fr.add("lots.estimated_harvest", "Récolte Est.");
        fr.add("lots.title", "Mes Lots");
        fr.add("common.summary", "Résumé");
        fr.add("table.actions", "Actions");
        fr.add("common.total", "Total");
        fr.add("filters.clear", "Effacer");
        fr.add("reports.title", "Rapports");
        fr.add("purchases.new", "Nouvel Achat");
        fr.add("purchases.mine", "Mes Achats");
        fr.add("shipments.mine", "Mes Expéditions");
        fr.add("events.title", "Événements");
        fr.add("events.recent", "Récents");
        fr.add("actions.refresh", "Actualiser");
        fr.add("actions.view", "Voir");
        fr.add("actions.edit", "Modifier");
        fr.add("actions.delete", "Supprimer");
        fr.add("filters.search_products", "Rechercher par produit");
        fr.add("filters.search_purchases", "Rechercher achats");
        fr.add("filters.search_shipments", "Rechercher expéditions");
        fr.add("filters.all_status", "Tous les statuts");
        fr.add("empty.lots.title", "Aucun lot");
        fr.add("empty.lots.subtitle", "Créez votre premier lot pour commencer");
        fr.add("empty.purchases.title", "Aucun achat");
        fr.add("empty.purchases.subtitle", "Vous n'avez pas encore fait d'achats");
        fr.add("empty.shipments.title", "Aucune expédition");
        fr.add("empty.shipments.subtitle", "Vous n'avez pas d'ordres assignés");
        fr.add("status.Registered", "Enregistré");
        fr.add("status.InProgress", "En cours");
        fr.add("status.Harvested", "Récolté");
        fr.add("status.Completed", "Terminé");
        fr.add("status.Cancelled", "Annulé");
        // Auth et connexion
        fr.add("auth.login_title", "Connexion");
        fr.add("auth.login_subtitle", "Entrez vos identifiants pour accéder");
        fr.add("auth.role_producer", "Producteur");
        fr.add("auth.role_consumer", "Consommateur");
        fr.add("auth.role_transporter", "Transporteur");
        fr.add("auth.role_admin", "Admin");
        fr.add("auth.logging_in", "Connexion...");
        fr.add("auth.login_button", "Se connecter");
        fr.add("auth.forgot_password", "Mot de passe oublié ?");
        fr.add("auth.no_account", "Pas de compte ?");
        fr.add("auth.create_account", "Créer un compte");
        fr.add("auth.login_success", "Connexion réussie");
        fr.add("auth.login_success_redirect", "Connexion réussie. Redirection vers le tableau de bord...");
        fr.add("auth.logout", "Se déconnecter");
        // Inscription spécifique
        fr.add("auth.register_title", "Inscription");
        fr.add("auth.register_subtitle", "Sélectionnez votre rôle et complétez vos données");
        fr.add("auth.role", "Rôle");
        fr.add("auth.producer", "Producteur");
        fr.add("auth.consumer", "Consommateur");
        fr.add("auth.transporter", "Transporteur");
        fr.add("auth.farm_name_optional", "Nom de la ferme (optionnel)");
        fr.add("auth.phone_optional", "Téléphone (optionnel)");
        fr.add("auth.registering", "Inscription...");
        fr.add("auth.register_button", "S'inscrire");
        fr.add("auth.register_success", "Inscription réussie !");
        fr.add("errors.register_error", "Erreur d'inscription");
        // Modales et actions communes
        fr.add("common.cancel", "Annuler");
        fr.add("common.save", "Enregistrer");
        fr.add("common.create", "Créer");
        fr.add("common.loading", "Chargement...");
        fr.add("common.confirm", "Confirmer");
        fr.add("common.product", "Produit");
        fr.add("common.quantity", "Quantité");
        fr.add("common.unit", "Unité");
        fr.add("common.status", "Statut");
        fr.add("modals.create_lot", "Créer Lot");
        fr.add("modals.edit_lot", "Modifier Lot");
        fr.add("modals.delete_lot", "Supprimer Lot");
        fr.add("common.delete_confirm", "Confirmez-vous vouloir supprimer cet élément ? Cette action ne peut pas être annulée.");
        fr.add("common.unit_kg", "kg");
        fr.add("common.unit_tn", "tn");
        fr.add("common.unit_qq", "qq");
        fr.add("common.per_page", "par page");
        // Dates et formats
        fr.add("formats.date_harvest", "Date estimée de récolte");
        fr.add("formats.date_harvest_iso", "Date estimée de récolte (ISO)");
        fr.add("formats.date_harvest_short", "Date estimée de récolte (AAAA-MM-JJ)");
        fr.add("formats.placeholder_date_iso", "2025-12-31T00:00:00Z");
        fr.add("formats.placeholder_date_short", "2025-12-31");
        // Erreurs et validations
        fr.add("errors.parse_error", "Erreur d'analyse");
        fr.add("errors.network_error", "Erreur réseau");
        fr.add("errors.unknown_error", "Erreur inconnue");
        fr.add("errors.login_error", "Erreur de connexion");
        fr.add("errors.response_error", "Erreur d'analyse de réponse");
        // Toasts et notifications
        fr.add("toasts.lot_created", "Lot créé");
        fr.add("toasts.lot_updated", "Lot mis à jour");
        fr.add("toasts.lot_deleted", "Lot supprimé");
        fr.add("toasts.filters_applied", "Filtres appliqués");
        // Rapports et navigation
        fr.add("nav.reports", "Rapports");
        fr.add("nav.events", "Événements");
        fr.add("nav.upcoming", "Prochainement");
        fr.add("reports.kpis", "KPIs");
        fr.add("reports.productive_indicators", "Prochainement : indicateurs productifs.");
        // Validations
        fr.add("validation.required", "{field} est obligatoire");
        fr.add("validation.min_length", "{field} doit avoir au moins {min} caractères");
        fr.add("validation.max_length", "{field} ne peut pas avoir plus de {max} caractères");
        fr.add("validation.email", "{field} doit être un e-mail valide");
        fr.add("validation.numeric", "{field} doit être un nombre valide");
        fr.add("validation.min_value", "{field} doit être supérieur ou égal à {min}");
        fr.add("validation.max_value", "{field} doit être inférieur ou égal à {max}");
        fr.add("validation.date_format", "{field} doit avoir un format de date valide");
        fr.add("validation.one_of", "{field} doit être l'un des : {options}");
        // Noms de champs
        fr.add("fields.email", "E-mail");
        fr.add("fields.password", "Mot de passe");
        fr.add("fields.full_name", "Nom complet");
        fr.add("fields.farm_name", "Nom de la ferme");
        fr.add("fields.phone", "Téléphone");
        fr.add("fields.product_name", "Nom du produit");
        fr.add("fields.quantity", "Quantité");
        fr.add("fields.unit", "Unité");
        fr.add("fields.estimated_harvest_date", "Date estimée de récolte");
        map.insert(Language::French, fr);

        // Deutsch
        let mut de = Translations::new(Language::German);
        de.add("app.title", "Kairos - Landwirtschaftliche Rückverfolgbarkeit");
        de.add("dashboard.producer", "Produzenten-Dashboard");
        de.add("dashboard.consumer", "Verbraucher-Dashboard");
        de.add("dashboard.transporter", "Transporteur-Dashboard");
        de.add("auth.login", "Anmelden");
        de.add("auth.register", "Registrieren");
        de.add("auth.email", "E-Mail");
        de.add("auth.password", "Passwort");
        de.add("auth.full_name", "Vollständiger Name");
        de.add("auth.farm_name", "Betriebsname");
        de.add("auth.phone", "Telefon");
        de.add("lots.create", "Los Erstellen");
        de.add("lots.list", "Los-Liste");
        de.add("lots.product_name", "Produktname");
        de.add("lots.crop_type", "Kulturar");
        de.add("lots.estimated_quantity", "Geschätzte Menge");
        de.add("lots.unit_of_measure", "Maßeinheit");
        de.add("lots.estimated_harvest_date", "Geschätztes Erntedatum");
        de.add("lots.code", "Code");
        de.add("lots.product", "Produkt");
        de.add("lots.status", "Status");
        de.add("lots.estimated_harvest", "Ernte Est.");
        de.add("lots.title", "Meine Lose");
        de.add("common.summary", "Zusammenfassung");
        de.add("table.actions", "Aktionen");
        de.add("common.total", "Gesamt");
        de.add("filters.clear", "Löschen");
        de.add("reports.title", "Berichte");
        de.add("purchases.new", "Neuer Kauf");
        de.add("purchases.mine", "Meine Käufe");
        de.add("shipments.mine", "Meine Sendungen");
        de.add("events.title", "Ereignisse");
        de.add("events.recent", "Kürzlich");
        de.add("actions.refresh", "Aktualisieren");
        de.add("actions.view", "Anzeigen");
        de.add("actions.edit", "Bearbeiten");
        de.add("actions.delete", "Löschen");
        de.add("filters.search_products", "Nach Produkt suchen");
        de.add("filters.search_purchases", "Käufe suchen");
        de.add("filters.search_shipments", "Sendungen suchen");
        de.add("filters.all_status", "Alle Status");
        de.add("empty.lots.title", "Keine Lose");
        de.add("empty.lots.subtitle", "Erstellen Sie Ihr erstes Los, um zu beginnen");
        de.add("empty.purchases.title", "Keine Käufe");
        de.add("empty.purchases.subtitle", "Sie haben noch keine Käufe getätigt");
        de.add("empty.shipments.title", "Keine Sendungen");
        de.add("empty.shipments.subtitle", "Sie haben keine zugewiesenen Aufträge");
        de.add("status.Registered", "Registriert");
        de.add("status.InProgress", "In Bearbeitung");
        de.add("status.Harvested", "Geerntet");
        de.add("status.Completed", "Abgeschlossen");
        de.add("status.Cancelled", "Abgebrochen");
        // Authentifizierung und Anmeldung
        de.add("auth.login_title", "Anmeldung");
        de.add("auth.login_subtitle", "Geben Sie Ihre Zugangsdaten ein, um zuzugreifen");
        de.add("auth.role_producer", "Produzent");
        de.add("auth.role_consumer", "Verbraucher");
        de.add("auth.role_transporter", "Transporteur");
        de.add("auth.role_admin", "Admin");
        de.add("auth.logging_in", "Anmeldung läuft...");
        de.add("auth.login_button", "Anmelden");
        de.add("auth.forgot_password", "Passwort vergessen?");
        de.add("auth.no_account", "Kein Konto?");
        de.add("auth.create_account", "Konto erstellen");
        de.add("auth.login_success", "Anmeldung erfolgreich");
        de.add("auth.login_success_redirect", "Anmeldung erfolgreich. Weiterleitung zum Dashboard...");
        de.add("auth.logout", "Abmelden");
        // Registrierung spezifisch
        de.add("auth.register_title", "Registrierung");
        de.add("auth.register_subtitle", "Wählen Sie Ihre Rolle und vervollständigen Sie Ihre Daten");
        de.add("auth.role", "Rolle");
        de.add("auth.producer", "Produzent");
        de.add("auth.consumer", "Verbraucher");
        de.add("auth.transporter", "Transporteur");
        de.add("auth.farm_name_optional", "Betriebsname (optional)");
        de.add("auth.phone_optional", "Telefon (optional)");
        de.add("auth.registering", "Registrierung läuft...");
        de.add("auth.register_button", "Registrieren");
        de.add("auth.register_success", "Registrierung erfolgreich!");
        de.add("errors.register_error", "Registrierungsfehler");
        // Modals und gemeinsame Aktionen
        de.add("common.cancel", "Abbrechen");
        de.add("common.save", "Speichern");
        de.add("common.create", "Erstellen");
        de.add("common.loading", "Laden...");
        de.add("common.confirm", "Bestätigen");
        de.add("common.product", "Produkt");
        de.add("common.quantity", "Menge");
        de.add("common.unit", "Einheit");
        de.add("common.status", "Status");
        de.add("modals.create_lot", "Los Erstellen");
        de.add("modals.edit_lot", "Los Bearbeiten");
        de.add("modals.delete_lot", "Los Löschen");
        de.add("common.delete_confirm", "Bestätigen Sie, dass Sie dieses Element löschen möchten? Diese Aktion kann nicht rückgängig gemacht werden.");
        de.add("common.unit_kg", "kg");
        de.add("common.unit_tn", "tn");
        de.add("common.unit_qq", "qq");
        de.add("common.per_page", "pro Seite");
        // Daten und Formate
        de.add("formats.date_harvest", "Geschätztes Erntedatum");
        de.add("formats.date_harvest_iso", "Geschätztes Erntedatum (ISO)");
        de.add("formats.date_harvest_short", "Geschätztes Erntedatum (JJJJ-MM-TT)");
        de.add("formats.placeholder_date_iso", "2025-12-31T00:00:00Z");
        de.add("formats.placeholder_date_short", "2025-12-31");
        // Fehler und Validierungen
        de.add("errors.parse_error", "Analysefehler");
        de.add("errors.network_error", "Netzwerkfehler");
        de.add("errors.unknown_error", "Unbekannter Fehler");
        de.add("errors.login_error", "Anmeldefehler");
        de.add("errors.response_error", "Fehler beim Analysieren der Antwort");
        // Toasts und Benachrichtigungen
        de.add("toasts.lot_created", "Los erstellt");
        de.add("toasts.lot_updated", "Los aktualisiert");
        de.add("toasts.lot_deleted", "Los gelöscht");
        de.add("toasts.filters_applied", "Filter angewendet");
        // Berichte und Navigation
        de.add("nav.reports", "Berichte");
        de.add("nav.events", "Ereignisse");
        de.add("nav.upcoming", "Demnächst");
        de.add("reports.kpis", "KPIs");
        de.add("reports.productive_indicators", "Demnächst: Produktive Indikatoren.");
        // Validierungen
        de.add("validation.required", "{field} ist erforderlich");
        de.add("validation.min_length", "{field} muss mindestens {min} Zeichen haben");
        de.add("validation.max_length", "{field} darf nicht mehr als {max} Zeichen haben");
        de.add("validation.email", "{field} muss eine gültige E-Mail-Adresse sein");
        de.add("validation.numeric", "{field} muss eine gültige Zahl sein");
        de.add("validation.min_value", "{field} muss größer oder gleich {min} sein");
        de.add("validation.max_value", "{field} muss kleiner oder gleich {max} sein");
        de.add("validation.date_format", "{field} muss ein gültiges Datumsformat haben");
        de.add("validation.one_of", "{field} muss eines der folgenden sein: {options}");
        // Feldnamen
        de.add("fields.email", "E-Mail");
        de.add("fields.password", "Passwort");
        de.add("fields.full_name", "Vollständiger Name");
        de.add("fields.farm_name", "Betriebsname");
        de.add("fields.phone", "Telefon");
        de.add("fields.product_name", "Produktname");
        de.add("fields.quantity", "Menge");
        de.add("fields.unit", "Einheit");
        de.add("fields.estimated_harvest_date", "Geschätztes Erntedatum");
        map.insert(Language::German, de);

        Mutex::new(map)
    });

    pub fn get_translation(language: Language, key: &str) -> String {
        let translations = TRANSLATIONS.lock().unwrap();
        if let Some(lang_translations) = translations.get(&language) {
            if let Some(translation) = lang_translations.get(key) {
                return translation.to_string();
            }
        }
        // Fallback to English if translation not found
        if let Some(en_translations) = translations.get(&Language::English) {
            if let Some(translation) = en_translations.get(key) {
                return translation.to_string();
            }
        }
        key.to_string()
    }

    pub fn get_language_translations(language: Language) -> Option<Translations> {
        let translations = TRANSLATIONS.lock().unwrap();
        translations.get(&language).cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_language_codes() {
        assert_eq!(Language::Spanish.code(), "es");
        assert_eq!(Language::Portuguese.code(), "pt");
        assert_eq!(Language::English.code(), "en");
    }

    #[test]
    fn test_translations() {
        assert_eq!(
            translations::get_translation(Language::Spanish, "app.title"),
            "Kairos - Trazabilidad Agrícola"
        );
        assert_eq!(
            translations::get_translation(Language::Portuguese, "app.title"),
            "Kairos - Rastreabilidade Agrícola"
        );
        assert_eq!(
            translations::get_translation(Language::English, "app.title"),
            "Kairos - Agricultural Traceability"
        );
    }
} 