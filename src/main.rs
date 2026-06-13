fn main() {
    
    // Airflow required for workers number

    let number_workers = 226.0;
    let elevation = 5300.0;

    let safety_factor = if elevation < 1500.0 {3.0}
        else if elevation < 3000.0 {4.0}
        else if elevation < 4000.0 {5.0}
        else {6.0};

    let q_tr = number_workers * safety_factor;

    // Airflow required for timber production

    let timber_cosumption = 0.80;
    let percent_timber_consumption = timber_cosumption * 100.0;
    let production = 600.0;

    let production_factor = if timber_cosumption < 0.2 {0.0}
        else if timber_cosumption < 0.4 {0.6}
        else if timber_cosumption < 0.7 {1.0}
        else {1.25};

    let q_ma = production * production_factor;

    // Airflow required for temperature for mine working

    let dry_bulb_temperature = 26.0;
    let average_air_velocity = if dry_bulb_temperature < 24.0 {0.0}
        else {30.0};

    let cross_sectional_area = 12.5;
    let high_temp_workings_count = 3.0;

    let q_temp = average_air_velocity * cross_sectional_area * high_temp_workings_count;

    // Airflow required for diesel fleet

    let equipment = "Scooptram";
    let model = "S10";
    let power_equipment = 104.0;
    let mechanical_availability = 0.9;
    let percent_mechanical_availability = mechanical_availability * 100.0;
    let utilization_factor = 0.6;
    let percent_utilization_factor = utilization_factor * 100.0;
    let equipment_count = 4.0;

    let q_equip = power_equipment * mechanical_availability * utilization_factor * equipment_count;

    // Airflow required for leakage

    let q_t1 = q_tr + q_ma + q_temp + q_equip;
    let q_leak = 0.15 * q_t1;

    // Total airflow required
    
    let q_total = q_t1 + q_leak;

    println!("----- AIRFLOW REQUIRED FOR WORKERS NUMBER ----");
    println!("In the mine there are {} workers in total.", number_workers);
    println!("The elevation is {} m.a.s.l.", elevation);
    println!("The factor is {} m3/min.", safety_factor);
    println!("The required airflow for workers is {} m3/min.", q_tr);
    println!("");
    println!("---- AIRFLOW REQUIRED FOR TIMBER PRODUCTION ----");
    println!("The timber consumption is {} %.", percent_timber_consumption);
    println!("The mine produce {} ton per day.", production);
    println!("The production factor was {} m3/min.", production_factor);
    println!("The required airflow for timber is {} m3/min.", q_ma);
    println!("");
    println!("---- AIRFLOW REQUIRED FOR TEMPERATURE WORKINGS ----");
    println!("The dry bulb temperature fo the mine is {}°C.", dry_bulb_temperature);
    println!("The average air velocity is {} m/min.", average_air_velocity);
    println!("The area of section is {} m2.", cross_sectional_area);
    println!("In {} workings the temperatures in more than 24°C.", high_temp_workings_count);
    println!("The required airflow for workings is {} m3/min.", q_temp);
    println!("");
    println!("---- AIRFLOW REQUIRED FOR DIESEL FLEET ----");
    println!("The mine has {} as equipment.", equipment);
    println!("The model is {}.", model);
    println!("The power of equitment is {} HP.", power_equipment);
    println!("The mecahanical availability is {} %.", percent_mechanical_availability);
    println!("The utilization factor is {} %.", percent_utilization_factor);
    println!("The required airflow for diesel fleet is {:.2} m3/min.", q_equip);
    println!("");
    println!("---- AIRFLOW REQUERID FOR LEAKAGE ----");
    println!("The required airflow for leakage is {} m3/min.", q_leak);
    println!("");
    println!("---- TOTAL AIRFLOW REQUIRED ----");
    println!("The total airflow required is {} m3/min.", q_total);    
}
