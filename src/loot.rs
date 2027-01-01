use macroquad::prelude::*;

#[derive(Clone, PartialEq)]
pub enum LootType {
    Currency,
    Consumable,
    Weapon,
    Armor,
    Material,
}

#[derive(Clone)]
pub struct LootItem {
    pub name: String,
    pub loot_type: LootType,
    pub rarity: LootRarity,
    pub value: u32,
    pub description: String,
}

impl LootItem {
    pub fn new(
        name: &str,
        loot_type: LootType,
        rarity: LootRarity,
        value: u32,
        description: &str,
    ) -> Self {
        Self {
            name: name.to_string(),
            loot_type,
            rarity,
            value,
            description: description.to_string(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub enum WeaponType {
    Sword,
    Dagger,
    Axe,
    Mace,
    Spear,
    Bow,
    Staff,
    Wand,
    Gun,
}

#[derive(Clone)]
pub struct Weapon {
    pub item: LootItem,
    pub weapon_type: WeaponType,
    pub damage: f32,
    pub attack_speed: f32,
    pub range: f32,
    pub knockback: f32,
}

impl Weapon {
    pub fn new(
        item: LootItem,
        weapon_type: WeaponType,
        damage: f32,
        attack_speed: f32,
        range: f32,
        knockback: f32,
    ) -> Self {
        Self {
            item,
            weapon_type,  
            damage,
            attack_speed,
            range,
            knockback,
        }
    }
}

pub fn create_starting_weapon() -> Weapon {
    Weapon::new(
        LootItem::new(
            "Iron Sword",
            LootType::Weapon,
            LootRarity::Common,
            25,
            "A basic iron sword.",
        ),
        WeaponType::Sword,
        20.0,
        0.4,
        170.0,
        600.0,
    )
}

pub fn create_dagger() -> Weapon {
    Weapon::new(
        LootItem::new(
            "Iron Dagger",
            LootType::Weapon,
            LootRarity::Common,
            20,
            "A small, quick blade.",
        ),
        WeaponType::Dagger,
        12.0,
        0.2,
        140.0,
        300.0,
    )
}

pub fn create_greatsword() -> Weapon {
    Weapon::new(
        LootItem::new(
            "Iron Greatsword",
            LootType::Weapon,
            LootRarity::Uncommon,
            50,
            "A massive iron greatsword.",
        ),
        WeaponType::Sword,
        35.0,
        0.8,
        190.0,
        900.0,
    )
}


#[derive(Clone, PartialEq)]
pub enum LootRarity {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
    Mythic,
}

#[derive(Clone)]
pub struct LootDrop {
    pub item: LootItem,
    pub x: f32,
    pub y: f32,
    pub collected: bool,
}

impl LootDrop {
    pub fn new(item: LootItem, x: f32, y: f32) -> Self {
        Self {
            item,
            x,
            y,
            collected: false,
        }
    }
}

#[derive(Clone)]
pub struct Inventory {
    pub items: Vec<LootItem>,
    pub weapons: Vec<Weapon>,
    pub currency: u32,
}

impl Inventory {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            weapons: Vec::new(),
            currency: 0,
        }
    }

    pub fn add_item(&mut self, item: LootItem) {
        if item.loot_type == LootType::Currency {
            self.currency += item.value;
        } else {
            self.items.push(item);
        }
    }

    pub fn add_weapon(&mut self, weapon: Weapon) {
        self.weapons.push(weapon);
    }

    pub fn purchase(&mut self, weapon: Weapon) -> bool{
        if self.currency < weapon.item.value 
        || self.weapons.iter().any(|owned| owned.item.name == weapon.item.name)
        {
            return false;
        }

        self.currency -= weapon.item.value;
        self.add_weapon(weapon);
        true
    }
}

pub fn generate_loot() -> LootItem {
    let roll = rand::gen_range(0, 100);

    match roll {
        0..=49 => LootItem::new(
            "Gold Coins",
            LootType::Currency,
            LootRarity::Common,
            10,
            "A small pile of gold coins.",
        ),

        50..=74 => LootItem::new(
            "Gold Coins",
            LootType::Currency,
            LootRarity::Uncommon,
            25,
            "A decent pile of gold coins.",
        ),

        75..=89 => LootItem::new(
            "Gold Coins",
            LootType::Currency,
            LootRarity::Rare,
            50,
            "A valuable pile of gold coins.",
        ),

        90..=97 => LootItem::new(
            "Gold Coins",
            LootType::Currency,
            LootRarity::Epic,
            100,
            "A large pile of gold coins.",
        ),

        _ => LootItem::new(
            "Gold Coins",
            LootType::Currency,
            LootRarity::Legendary,
            250,
            "An enormous pile of gold coins.",
        ),
    }
}

pub fn create_shop_stock() -> Vec<Weapon> {
    vec![
        create_dagger(),
        create_greatsword(),
    ]
}