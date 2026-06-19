mod core;

use std::io;

fn main() {

    println!("---- AIRFLOW REQUIRED FOR NUMBER OF WORKERS ----");
    println!("Number of workers in the mine: ");
    let mut workers_input = String::new();
    let _ = io::stdin().read_line(&mut workers_input);
    let workers: u32 = workers_input.trim().parse().expect("Error.");

    println!("Elevation of the mine: ");
    let mut elevation_input = String::new();
    let _ = io::stdin().read_line(&mut elevation_input);
    let elevation: u32 = elevation_input.trim().parse().expect("Error.");

    let q_workers = core::AirflowReqWorkers {
        workers,
        elevation,
    };

    println!("");
    println!("---- AIRFLOW REQUIRED FOR TIMBER CONSUMPTION ----");
    println!("Timber consumption: ");
    let mut timber_consumption_input = String::new();
    let _ = io::stdin().read_line(&mut timber_consumption_input);
    let timber_consumption: f64 = timber_consumption_input.trim().parse().expect("Error.");

    println!("Production: ");
    let mut production_input = String::new();
    let _ = io::stdin().read_line(&mut production_input);
    let production: f64 = production_input.trim().parse().expect("Error.");
    
    let q_timber = core::AirflowReqTimber {
        timber_consumption,
        production,
    };

    println!("");
    println!("---- AIRFLOW REQUIRED FOR TIMBER CONSUMPTION ----");

    println!("Dry bulb temperature: ");
    let mut dry_bulb_temp_input = String::new();
    let _ = io::stdin().read_line(&mut dry_bulb_temp_input);
    let dry_bulb_temp : u32 = dry_bulb_temp_input.trim().parse().expect("Error.");

    println!("Working area: ");
    let mut working_area_input = String::new();
    let _ = io::stdin().read_line(&mut working_area_input);
    let working_area: f64 = working_area_input.trim().parse().expect("Error.");

    println!("Workings numbers: ");
    let mut workings_number_input = String::new();
    let _ = io::stdin().read_line(&mut workings_number_input);
    let workings_number: u32 = workings_number_input.trim().parse().expect("Error.");

    
    let q_temperatura = core::AirflowReqTemp{
        dry_bulb_temp,
        working_area,
        workings_number,
    };

    println!("");
    println!("---- AIRFLOW REQUIRED FOR DIESEL FLEET ----");

    println!("Equipments: ");
    let mut count_input = String::new(); 
    let _ = io::stdin().read_line(&mut count_input);
    let count: usize = count_input.trim().parse().expect("Error.");

    let mut airflow_equipment: f64 = 0.0;

    for i in 1..=count{
        println!("");
        println!("Equipment {}", i);
        println!("Power (HP): ");
        let mut equipment_power_input = String::new();
        let _ = io::stdin().read_line(&mut equipment_power_input);
        let equipment_power: f64 = equipment_power_input.trim().parse().expect("Error.");

        println!("Mechanic availability: ");
        let mut equipment_mech_availability_input = String::new();
        let _ = io::stdin().read_line(&mut equipment_mech_availability_input);
        let equipment_mech_availability: f64 = equipment_mech_availability_input.trim().parse().expect("Error.");
    
        println!("Utilization factor: ");
        let mut equipment_util_factor_input = String::new();
        let _ = io::stdin().read_line(&mut equipment_util_factor_input);
        let equipment_util_factor: f64 = equipment_util_factor_input.trim().parse().expect("Error.");

        println!("Count: ");
        let mut equipment_count_input = String::new(); 
        let _ = io::stdin().read_line(&mut equipment_count_input);
        let equipment_count: u32 = equipment_count_input.trim().parse().expect("Error.");  
        
        let q_equipment = core::AirflowReqEquipment{
            equipment_count,
            equipment_power,
            equipment_mech_availability,
            equipment_util_factor,
        };

        airflow_equipment += q_equipment.q_equip();
    }; 
   

    let airflow_workers = q_workers.q_work();
    let airflow_timber = q_timber.q_timb();
    let airflow_temperature = q_temperatura.q_temp();

    let _airflow_t1: f64 = airflow_workers + airflow_timber + airflow_temperature + airflow_equipment;
    let airflow_leak: f64 = 0.15 * _airflow_t1;
    let airflow_total: f64 = _airflow_t1 + airflow_leak;

    const KCFM: f64 = 0.0353147;

    let airflow_workers_kcfm = airflow_workers * KCFM;
    let airflow_timber_kcfm = airflow_timber * KCFM;
    let airflow_temperature_kcfm = airflow_temperature * KCFM;
    let airflow_equipment_kcfm = airflow_equipment * KCFM;
    let airflow_leak_kcfm = airflow_leak * KCFM;
    let airflow_total_kcfm = airflow_total * KCFM;

    println!("");
    println!("---- REPORT M3/MIN ----");
    println!("The airflow required for workers is: {:.2} m3/min", airflow_workers);
    println!("The airflow required for timber consumption is {:.2} m3/min", airflow_timber);
    println!("The airflow required for temperature in workings are {:.2} m3/min", airflow_temperature);
    println!("The airflow required for equipment is {:.2} m3/min", airflow_equipment);
    println!("The airflow required for leakage is {:.2} m3/min", airflow_leak);
    println!("The total airflow required for the mine are {:.2} m3/min.", airflow_total);


    println!("");
    println!("---- REPORT KCFM ----");
    println!("The airflow required for workers is: {:.2} kcfm", airflow_workers_kcfm);
    println!("The airflow required for timber consumption is {:.2} kcfm", airflow_timber_kcfm);
    println!("The airflow required for temperature in workings are {:.2} kcfm", airflow_temperature_kcfm);
    println!("The airflow required for equipment is {:.2} kcfm", airflow_equipment_kcfm);
    println!("The airflow required for leakage is {:.2} kcfm", airflow_leak_kcfm);
    println!("The total airflow required for the mine are {:.2} kcfm", airflow_total_kcfm);

    let mut pause = String::new();
    let _ = io::stdin().read_line(&mut pause);

}
