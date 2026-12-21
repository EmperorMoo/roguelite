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
    pub currency: u32,
}

impl Inventory {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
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
}