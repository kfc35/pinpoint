///! Module dealing with the assigned axes for a given day of Pinpoint.
use bevy::prelude::*;
use chrono::{Datelike, NaiveDate};

use crate::{
    StartDateTime,
    ui::{image_node_with_texture_atlas, pinpoint_font},
};

// 2026/08/09
const APP_BEGIN_NAIVE_DATE: NaiveDate = NaiveDate::from_ymd_opt(2026, 08, 09).unwrap();

/// Contains the axes for a given day of Pinpoint.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Axes {
    horizontal: AxisSpectrum,
    vertical: AxisSpectrum,
}

impl Axes {
    pub(crate) fn horizontal(&self) -> AxisSpectrum {
        self.horizontal
    }

    pub(crate) fn vertical(&self) -> AxisSpectrum {
        self.vertical
    }
}

/// Holds a possible axis that can be used for a given game.
/// The first entry is left/up. The right entry is right/bottom.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct AxisSpectrum(&'static str, &'static str);

impl AxisSpectrum {
    pub(crate) fn first(&self) -> &'static str {
        self.0
    }

    pub(crate) fn second(&self) -> &'static str {
        self.1
    }
}

/// Returns the Axes for a given day.
fn get_axes(start_date_time: &Res<StartDateTime>) -> Axes {
    let index = (start_date_time.naive_date.num_days_from_ce()
        - APP_BEGIN_NAIVE_DATE.num_days_from_ce())
        % (AXIS_SPECTRA.len() as i32 / 2);

    Axes {
        horizontal: AXIS_SPECTRA[(index * 2) as usize],
        vertical: AXIS_SPECTRA[(index * 2 + 1) as usize],
    }
}

/// Returns the axes as a compass scene
pub(crate) fn axes_descriptions(date: &Res<StartDateTime>) -> impl Scene {
    let axes = get_axes(date);
    let date = date.date.clone();
    bsn! {
        Node {
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Stretch,
            align_items: AlignItems::Stretch,
            row_gap: px(2),
            max_width: percent(100),
        }
        Children [
            Node {
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                width: percent(100),
            }
            Children [
                Text::new(format!("Axes for {}", date))
                pinpoint_font()
                TextFont {
                    font_size: FontSize::Rem(0.7)
                }
                TextLayout::justify(Justify::Center)
            ]
            ,
            axis_vertical_desc(axes.vertical().first(), 0),
            axis_horizontal_desc(axes.horizontal().first(), axes.horizontal().second()),
            axis_vertical_desc(axes.vertical().second(), 1),
        ]
    }
}

fn axis_vertical_desc(axis: &'static str, image_index: usize) -> Box<dyn Scene> {
    if image_index == 0 {
        // Pointing Up
        Box::new(bsn! {
            Node {
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                width: percent(100),
                padding: px(5),
                row_gap: px(5),
            }
            Children [
                Node {
                    width: px(300),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                }
                Children[
                    axis_text(axis)
                    TextLayout::justify(Justify::Center)
                ],

                arrow_image_node(image_index),
            ]
        })
    } else {
        Box::new(bsn! {
            Node {
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                width: percent(100),
                padding: px(5),
                row_gap: px(5),
            }
            Children [
                // Ordering of children is different.
                arrow_image_node(image_index),

                Node {
                    width: px(300),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                }
                Children[
                    axis_text(axis)
                    TextLayout::justify(Justify::Center)
                ],
            ]
        })
    }
}

fn axis_horizontal_desc(left_axis: &'static str, right_axis: &'static str) -> impl Scene {
    bsn! {
        Node {
            flex_direction: FlexDirection::Row,
            // flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            width: percent(100),
            column_gap: px(2),
            padding: UiRect::horizontal(px(5)),
        }
        Children [
            Node {
                flex_direction: FlexDirection::Row,
                // flex_wrap: FlexWrap::Wrap,
                width: percent(49),
                justify_content: JustifyContent::End,
                align_items: AlignItems::Center,
                column_gap: px(6),
            }
            Children [
                Node
                Children[
                    axis_text(left_axis)
                    TextLayout {
                        justify: Justify::End,
                        linebreak: LineBreak::WordOrCharacter,
                    }
                ],

                arrow_image_node(2),
            ],

            Node {
                flex_direction: FlexDirection::Row,
                width: percent(49),
                justify_content: JustifyContent::Start,
                align_items: AlignItems::Center,
                column_gap: px(6),
            }
            Children [
                arrow_image_node(3),

                Node
                Children[
                    axis_text(right_axis),
                ],
            ],
        ]
    }
}

fn axis_text(axis: &'static str) -> impl Scene {
    bsn! {
        Text::new(axis)
        TextFont {
            font_size: FontSize::Rem(0.7),
        }
        pinpoint_font()
        TextLayout::linebreak(LineBreak::WordOrCharacter)
    }
}

fn arrow_image_node(image_index: usize) -> impl Scene {
    bsn! {
        Node {
            min_width: px(15),
            min_height: px(15),
        }
        image_node_with_texture_atlas("game_area/arrows.png", UVec2::splat(15), image_index, 4)
    }
}

const AXIS_SPECTRA: [AxisSpectrum; 296] = [
    // Seasons
    AxisSpectrum("Springy", "Summery"),
    AxisSpectrum("Autumnal", "Wintry"),
    // Directions
    AxisSpectrum("Western", "Eastern"),
    AxisSpectrum("Northern", "Southern"),
    // East vs West coast cities
    AxisSpectrum("NYC", "BOS"),
    AxisSpectrum("SF", "LA"),
    // Knowledge
    AxisSpectrum("Obscure", "Well Known"),
    AxisSpectrum("Important", "Trivial"),
    // Moments
    AxisSpectrum("Rare", "Common"),
    AxisSpectrum("Unpleasant", "Enjoyable"),
    // Food
    AxisSpectrum("Breakfast", "Dinner"),
    AxisSpectrum("Diet", "Indulgent"),
    // Activities
    AxisSpectrum("Overhyped", "Secret"),
    AxisSpectrum("Fun", "Interesting"),
    // Attraction
    AxisSpectrum("Cliche", "Unique"),
    AxisSpectrum("Attractive", "Turn off"),
    // Flavor
    AxisSpectrum("Sweet", "Savory"),
    AxisSpectrum("Salty", "Sour"),
    // Dreams
    AxisSpectrum("Nightmare", "Pleasant Dream"),
    AxisSpectrum("Implausible", "Plausible"),
    // Worldly Phenomenon
    AxisSpectrum("Aquatic", "Terrestrial"),
    AxisSpectrum("Interactable", "Keep a Safe Distance"),
    // Occupations
    AxisSpectrum("Chore", "Job"),
    AxisSpectrum("Requires Special Tools", "Use Bare Hands"),
    // Desires
    AxisSpectrum("Want", "Need"),
    AxisSpectrum("For World", "For Self"),
    // Music
    AxisSpectrum("Study Mix", "Karaoke"),
    AxisSpectrum("Hidden Gem", "Popular"),
    // Food (pizza / sandwich)
    AxisSpectrum("Pizza Topping", "Sandwich Filling"),
    AxisSpectrum("Want More Of", "Remove"),
    // Technology related
    AxisSpectrum("Creates Problems", "Solves Problems"),
    AxisSpectrum("Man-made", "Natural Phenomenon"),
    // Spoken
    AxisSpectrum("Corny", "Cool"),
    AxisSpectrum("Said on a Date", "Said while Networking"),
    // Recipes
    AxisSpectrum("Quick", "Time Intensive"),
    AxisSpectrum("Potluck Dish", "Meal for One"),
    // Actions
    AxisSpectrum("Performative", "Genuine"),
    AxisSpectrum("Rewarded", "Despicable"),
    // Hobbies
    AxisSpectrum("Not Worth Doing", "Worth Doing"),
    AxisSpectrum("Hobby", "Hustle"),
    // Topics
    AxisSpectrum("Heavily Debated", "Everyone Agrees"),
    AxisSpectrum("Serious Convo", "Casual Convo"),
    // Another Diet food thing
    AxisSpectrum("Diet Food", "Comfort Food"),
    AxisSpectrum("Prefer Plain", "Prefer Spicy"),
    // Time
    AxisSpectrum("Ephemeral", "Long Lasting"),
    AxisSpectrum("Memorable", "Forgotten"),
    // Asian Stuff
    AxisSpectrum("Asian", "Asian American"),
    AxisSpectrum("Appreciated by Outsiders", "Subject to Xenophobia"),
    // Baking/Frying
    AxisSpectrum("Baked", "Fried"),
    AxisSpectrum(
        "Better to make it yourself",
        "Someone else should make it for me",
    ),
    // More Knowledge
    AxisSpectrum("Rarely Interacted With", "Commonly Interacted With"),
    AxisSpectrum(
        "Easy to Understand",
        "Hard to Grasp or Not Fully Understood",
    ),
    // Tools
    AxisSpectrum("Kitchen Related", "Other Household Items"),
    AxisSpectrum("Non Intuitive Controls", "Easy to Use"),
    // Statements
    AxisSpectrum(
        "Shared with strangers on the Internet",
        "Shared with people IRL",
    ),
    AxisSpectrum("Usually Kept to Self", "No Problem Sharing with Everyone"),
    // Music
    AxisSpectrum("Refuse to dance to", "I will dance to it"),
    AxisSpectrum("Earworm (derogatory)", "Earworm (affectionately)"),
    // Money to Value
    AxisSpectrum("Cheap", "Pricey"),
    AxisSpectrum("Underestimated", "Overestimated"),
    // Cereal
    AxisSpectrum("Marketed to Children Only", "For Everyone"),
    AxisSpectrum("Bad Cereal", "Good Cereal"),
    // Drinks
    AxisSpectrum("Special Order", "Common Order"),
    AxisSpectrum("Frozen Drink", "Hot Drink"),
    // Approachability
    AxisSpectrum("Friendly to Approach", "Daunting to Approach"),
    AxisSpectrum("Want to be closer to", "Ignore at all costs"),
    // Must do in NYC
    AxisSpectrum("Would never recommend", "Must do"),
    AxisSpectrum("Northern Bronx", "Southern Brooklyn"),
    // History
    AxisSpectrum(
        "Back towards the Start of Written Human History",
        "The Last 100 Years towards Today",
    ),
    AxisSpectrum("Important Event", "Insignificant Event"),
    // Exercise
    AxisSpectrum("Does Nothing", "So Many Benefits"),
    AxisSpectrum("Easy Exercise", "Difficult Exercise"),
    // Tasks
    AxisSpectrum("Requires a short amount of time", "Requires a lot of time"),
    AxisSpectrum("Worth it to hire someone to do", "DIY"),
    // Books
    AxisSpectrum("Short Novel", "Long Novel"),
    AxisSpectrum("Critically Acclaimed", "Personally Memorable"),
    // Forthcoming / Honesty
    AxisSpectrum("Criticism", "Compliment"),
    AxisSpectrum("Keep to Yourself", "Tell the Other Person"),
    //
    AxisSpectrum("Annoying", "Satisfying"),
    AxisSpectrum("Rare", "Common"),
    // Partying
    AxisSpectrum("Bar/Club Outing", "House Party"),
    AxisSpectrum("Enjoyable Aspect", "Unenjoyable Aspect"),
    // Cute / Cool
    AxisSpectrum("Cute", "Cool"),
    AxisSpectrum("Mainstream", "Counter Culture"),
    // The Week
    AxisSpectrum("Monday", "Friday"),
    AxisSpectrum("Morning", "Night"),
    // Distraction related
    AxisSpectrum("Fragrant", "Visually Striking"),
    AxisSpectrum("Appreciate for a While", "Appreciate for a Second"),
    // Personality (Big 5)
    AxisSpectrum("More Introverted", "More Extroverted"),
    AxisSpectrum("More Agreeable", "More Disagreeable"),
    // Liquids
    AxisSpectrum("Viscous", "Runny"),
    AxisSpectrum("Would put my hand in", "Would not touch"),
    // Wants
    AxisSpectrum("Premature Desire", "Mature Desire"),
    AxisSpectrum("Big Desire", "Small Desire"),
    // Sport / Game
    AxisSpectrum("Sport", "Game"),
    AxisSpectrum("Physical", "Mental"),
    // Numbers Related
    AxisSpectrum("Not Enough Exist", "Too Many Exist"),
    AxisSpectrum(
        "Current Quantity is Problematic for Society",
        "Just Personal Opinion",
    ),
    // D&D Alignment
    AxisSpectrum("Lawful Alignment", "Chaotic Alignment"),
    AxisSpectrum("Good Alignment", "Evil Alignment"),
    // Start / Finish
    AxisSpectrum("Easy to Start", "Difficult to Start"),
    AxisSpectrum("Difficult to Finish", "Easy to Finish"),
    // Size
    AxisSpectrum("Thin", "Thick"),
    AxisSpectrum("Long", "Short"),
    // Longevity of Goods
    AxisSpectrum("Old one is fine", "Would replace with an upgrade"),
    AxisSpectrum("Would get repaired", "Would Toss if Malfunctioning"),
    // Popularity
    AxisSpectrum("Lacking Popularity", "Trendy"),
    AxisSpectrum("Should go away", "Should be more Popular"),
    // Fruit/Vegetable Ingredients
    AxisSpectrum("Fruit", "Vegetable"),
    AxisSpectrum("Usually Eaten Raw", "Usually Eaten Cooked"),
    // Predictions
    AxisSpectrum("Impossibility", "Will bet money will happen"),
    AxisSpectrum("Dream come true", "Despair Scenario"),
    // Halloween Costumes
    AxisSpectrum("Funny Costume Idea", "Interesting Costume Idea"),
    AxisSpectrum("High Effort", "Low Effort"),
    // Girl / Boy Dinner
    AxisSpectrum("\"Boy Dinner\"", "\"Girl Dinner\""),
    AxisSpectrum("More Protein", "More Carb"),
    // Talents
    AxisSpectrum("Good at Music", "Good at Acting"),
    AxisSpectrum("Attractive", "Funny"),
    // Restaurants / Fast Food
    AxisSpectrum(
        "Would patronize for Lunch",
        "Would patronize after a night out",
    ),
    AxisSpectrum(
        "Always looking for a reason to go",
        "Only randomly crave / must be in the mood",
    ),
    // Instruments
    AxisSpectrum(
        "Instrument produces neat sound",
        "Instrument looks Impressive to Play",
    ),
    AxisSpectrum(
        "Clue Giver Always Wanted to Learn / Enjoy Playing",
        "Clue Giver has No Interest in Playing",
    ),
    // Made up names
    AxisSpectrum("Dated First Name", "Fashionable First Name"),
    AxisSpectrum("Cool Last Name", "Boring Last Name"),
    // Scary
    AxisSpectrum("Less Scary", "More Scary"),
    AxisSpectrum("Dangerous", "Harmless"),
    // Halloween Treat
    AxisSpectrum("Throw Away Halloween Treat", "Coveted Halloween Treat"),
    AxisSpectrum("Common", "Rare"),
    // Influencers
    AxisSpectrum("Underrated Influencer", "Popular Influencer"),
    AxisSpectrum("Entertaining Influencer", "Helpful Influencer"),
    // Energy
    AxisSpectrum("Calming", "Energizing"),
    AxisSpectrum("Intellectually", "Physically"),
    // Foreign/English phrases
    AxisSpectrum(
        "borrowed/foreign expression",
        "well understood english idiom",
    ),
    AxisSpectrum(
        "used a lot in english conversation",
        "used little in english conversation",
    ),
    // Function / Aesthetics
    AxisSpectrum("Purely Functional", "Purely Aesthetics"),
    AxisSpectrum("Found in the Home", "Found in the Office"),
    // Books / Reads
    AxisSpectrum("Read for School / Jobs", "Read for Leisure"),
    AxisSpectrum("Worthy of Reading", "Regretful Read"),
    // Waiting
    AxisSpectrum("Uncomfortable Wait", "Comfortable Wait"),
    AxisSpectrum("Long Wait", "Short Wait"),
    // Sickness spreading
    AxisSpectrum("Not considered by the common person", "Noticed by Everyone"),
    AxisSpectrum(
        "Will definitely spread sickness",
        "Does not spread sickness",
    ),
    // Texture
    AxisSpectrum("Moist", "Juicy"),
    AxisSpectrum("Squishy", "Firm"),
    // Trends & Opinions
    AxisSpectrum("2000", "Now"),
    AxisSpectrum(
        "Popular and Clue Giver Likes",
        "Popular but Clue Giver Dislikes",
    ),
    // Medical
    AxisSpectrum(
        "Scientific Medical Solution",
        "Alternative Medical Solution",
    ),
    AxisSpectrum(
        "For treating the most severe conditions",
        "For treating the most mild condition",
    ),
    // Superpowers
    AxisSpectrum("Attractive Superpower", "Scary Superpower"),
    AxisSpectrum("Niche Superpower", "Simple Superpower"),
    // Outsourcing
    AxisSpectrum(
        "Would not outsource to a machine",
        "Would not outsource to another human",
    ),
    AxisSpectrum("Things I want to do", "Things I do not want to do"),
    // Halloween themed again
    AxisSpectrum("Disgusting", "Scary"),
    AxisSpectrum("Entertaining", "Serious"),
    // Ghost actions
    AxisSpectrum("A ghost must have done it", "Your rude roommate did it"),
    AxisSpectrum("Very concerning", "Of No Concern"),
    // Witches
    AxisSpectrum(
        "Makes a potion more detrimental",
        "Makes a potion more beneficial",
    ),
    AxisSpectrum(
        "Tasty Witch's Brew Ingredients",
        "Disgusting Witch's Brew Ingredient",
    ),
    // Omens
    AxisSpectrum("Bad omen", "Good omen"),
    AxisSpectrum("Quotidian", "Esoteric"),
    // Mischief
    AxisSpectrum("Prank", "Misdemeanor"),
    AxisSpectrum(
        "Early Morning before people wake up",
        "Under Cover of Night",
    ),
    // Twilight related
    AxisSpectrum(
        "More likely to be a vampire",
        "More likely to be a werewolf",
    ),
    AxisSpectrum("More prone to love at first sight", "Not the romantic type"),
    // Victims in Movies
    AxisSpectrum("First to be off-ed", "\"Final Girl\""),
    AxisSpectrum(
        "Can run circles around the horror movie villain",
        "Acts like an idiot",
    ),
    // hauntings
    AxisSpectrum("has bad vibes", "has good vibes"),
    AxisSpectrum(
        "has many spirits haunting its grounds",
        "no ghosts found here",
    ),
    // marathon
    AxisSpectrum("tiring to marathon", "fun to marathon"),
    AxisSpectrum("expensive", "cheap"),
    // daylight savings
    AxisSpectrum("Low Effort", "High Effort"),
    AxisSpectrum(
        "Done during the extra hour at the end of daylight savings",
        "Done to prepare for the loss of an hour at the start of daylight savings",
    ),
    // drinks
    AxisSpectrum("Warm Weather Drink", "Cool Weather Drink"),
    AxisSpectrum(
        "Could have it regularly without judgment",
        "Seasonal / Restricted to certain times",
    ),
    // spring/autumn
    AxisSpectrum("Spring", "Autumn"),
    AxisSpectrum("Enjoyable Aspect", "Unenjoyable Aspect"),
    // holiday foods
    AxisSpectrum("Savory", "Sweet"),
    AxisSpectrum(
        "Food eaten at Thanksgiving time",
        "Food eaten at Christmas time",
    ),
    // soup/stew
    AxisSpectrum("Soup", "Ste"),
    AxisSpectrum("Max Healthy, No Flavor", "Max Flavor, Not Healthy"),
    // entering and leaving
    AxisSpectrum("Difficult to Leave", "Easy to Leave"),
    AxisSpectrum("Easy to Enter", "Difficult to Enter"),
    // belligerent acts
    AxisSpectrum("Microaggression", "Personal Act of War"),
    AxisSpectrum("Immediately Taken Seriously", "This must be a joke"),
    // Dancing
    AxisSpectrum("Fun", "Memorable"),
    AxisSpectrum("Simple Dance (Move)", "Skillful Dance (Move)"),
    // clue giver interests
    AxisSpectrum("Clue giver does not like this", "Clue giver likes this"),
    AxisSpectrum("Highbrow Interest", "Nerdy / Dorky / Geeky Interest"),
    // Support
    AxisSpectrum("Personally For", "Personally Against"),
    AxisSpectrum("Societal Support", "Fringe Support"),
    // Storytelling / Sentences
    AxisSpectrum("Extraneous Detail", "Useful to Know"),
    AxisSpectrum(
        "Articulated often literally",
        "Articulated rarely literally",
    ),
    // Lies
    AxisSpectrum("Harmless Lie", "Harmful Lie"),
    AxisSpectrum("No need to doubt", "Very Doubtful"),
    // Romantic / Creepy
    AxisSpectrum("Romantic", "Creepy"),
    AxisSpectrum(
        "Married / In an established Relationship",
        "During Courtship / First Date",
    ),
    // Plants
    AxisSpectrum("Small Plant", "Big Plant"),
    AxisSpectrum("Should be kept outside", "Inside the Home"),
    // Cozy /
    AxisSpectrum("Warm", "Cool"),
    AxisSpectrum("Comfortable", "Uncomfortable"),
    // Art / Aesthetic
    AxisSpectrum("Art", "Not Art"),
    AxisSpectrum("Aesthetic", "Not Aesthetic"),
    // Fashion
    AxisSpectrum("Formal", "Informal"),
    AxisSpectrum("Stylish", "Dated"),
    // Size & Quantity
    AxisSpectrum("Microscopic", "Gargantuan"),
    AxisSpectrum("Large Quantity", "Small Quantity"),
    // Nutrition
    AxisSpectrum("Junk Food", "Nutritious"),
    AxisSpectrum("Very Addictive", "Not Addictive"),
    AxisSpectrum("Work", "Free Time"),
    AxisSpectrum("Fun", "Not Fun"),
    // Leadership
    AxisSpectrum("Leader", "Follower"),
    AxisSpectrum("Competent", "Incompetent"),
    // Soul
    AxisSpectrum("Soulful", "Soulless"),
    AxisSpectrum("Popular", "Unpopular"),
    // Gym vs Park
    AxisSpectrum("Gym activity", "Park Activity"),
    AxisSpectrum("Needs rare equipment", "Can be done anywhere"),
    // Leftovers
    AxisSpectrum("Takes up space", "Spoils faster/easier"),
    AxisSpectrum("Makes good leftovers", "Better to have fresh"),
    // Thanksgiving
    AxisSpectrum("Taken for Granted", "Appreciated"),
    AxisSpectrum("Deserving of appreciation", "Low Bar"),
    // Shopping
    AxisSpectrum("Procure from a Small Shop", "Procure from a Big Retailer"),
    AxisSpectrum("Buy for Self", "Buy as a Holiday Gift"),
    // Another aspect of gifting
    AxisSpectrum("Useful", "Fun"),
    AxisSpectrum(
        "Will personally buy at full price",
        "A gift that could be given to you",
    ),
    // Ornaments
    AxisSpectrum("Kitchy Ornament", "Tasteful Ornament"),
    AxisSpectrum("Modern", "Retro"),
    // More Personality
    AxisSpectrum("More of a Giver", "More of a Receiver"),
    AxisSpectrum("More talkative", "Less talkative"),
    // Advent Calendars
    AxisSpectrum("Lame Advent Calendar", "Fun Advent Calendar"),
    AxisSpectrum("Pricey", "Cheap"),
    // Home Alone
    AxisSpectrum("Easily overcome", "May kill you"),
    AxisSpectrum("Home Alone House Trap", "Actual Home Security"),
    // Christmas Songs
    AxisSpectrum("Deep Cut Christmas Song", "Classic Christmas Song"),
    AxisSpectrum("Clue Giver Likes", "Clue Giver Dislikes"),
    // Music Idols
    AxisSpectrum("Great Vocalist", "Great Visual"),
    AxisSpectrum("Great Dancer", " Great Stage Presence / Charm"),
    // Passwords
    AxisSpectrum("Weak Password", "Strong Password"),
    AxisSpectrum("Funny Password", "Clever Password"),
    // More Occupations
    AxisSpectrum("Job", "Hobby"),
    AxisSpectrum("Requires Precision", " Can Eyeball or Estimate"),
    // Christmas Cookies
    AxisSpectrum("Background Cookie", "Star of the Cookie Box"),
    AxisSpectrum("Soft", "Crisp"),
    // Trash/Treasure
    AxisSpectrum("No Emotional Attachment", "Emotionally Attached"),
    AxisSpectrum("Treasure", "Trash"),
    // Appetizers
    AxisSpectrum("Homemade Hors d'oeuvres", "Upscale Hors d'oeuvres"),
    AxisSpectrum("Having Seconds", "Avoiding"),
    // Plants again
    AxisSpectrum("Shade Dweller", "Direct Sun all of the time"),
    AxisSpectrum("Water Frequently", "Sparse Watering"),
    // Eating habits
    AxisSpectrum("Prefers Savory", "Prefers Sweet"),
    AxisSpectrum("Loves to go out to eat", "Loves to cook/bake"),
    // Games
    AxisSpectrum("Less Fun", "More Fun"),
    AxisSpectrum("Complicated Game", "Simple Game"),
    // Events
    AxisSpectrum("Cluegiver Would Not Attend", "Cluegiver Would Attend"),
    AxisSpectrum("Occurs More Often", "Occurs Less Often"),
    // Discussion
    AxisSpectrum("Frequently Discussed", "Rarely Discussed"),
    AxisSpectrum("Should be Discussed More", "Should be Discussed Less"),
    // Power
    AxisSpectrum("Energy Efficient", "Resource Intensive"),
    AxisSpectrum("Valuable", "Frivolous"),
    // Personality
    AxisSpectrum("Early Bird", "Night Owl"),
    AxisSpectrum("Planner", "Procrastinator"),
    // Mascots
    AxisSpectrum("Adorable Mascot / Character", "Cool Mascot / Character"),
    AxisSpectrum("Popular with Women", "Popular with Men"),
    // Potato Chips
    AxisSpectrum("Underrated", "Overrated"),
    AxisSpectrum("Standard Potato Chip Flavor", "Special Potato Chip Flavor"),
    // Emotional Topics
    AxisSpectrum("Sadness Inducing", "Anger Inducing"),
    AxisSpectrum("Political", "Personal"),
    // Cookies
    AxisSpectrum("Chewy Cookie", "Crisp Cookie"),
    AxisSpectrum("Could eat multiple", "Just one is enough"),
    //
    AxisSpectrum("For a Junk Journal", "For a Scrap Book"),
    AxisSpectrum("Visually Striking", "Informational"),
    // Insufficient / Excessive
    AxisSpectrum("Insufficient", "Excessive"),
    AxisSpectrum("Broadly Agreed", "Hot Take"),
    // Holiday Cheer
    AxisSpectrum("Secular", "Religious"),
    AxisSpectrum("Spreads Holiday Cheer", "Makes you roll your eyes"),
    // Holiday Plans
    AxisSpectrum("On Christmas Eve", "On New Year's Eve"),
    AxisSpectrum("Preferred Activity", "Would Hate Doing This"),
    // Christmas Characters
    AxisSpectrum("Scrooge", "Santa"),
    AxisSpectrum("Rudolph", "The Grinch"),
    // Holiday / Vacation
    AxisSpectrum("Holiday", "Vacation Day"),
    AxisSpectrum("Adventure", "Debauchery"),
    // Spices
    AxisSpectrum("Seasonal Spice", "Anytime Spice"),
    AxisSpectrum("Single Cuisine Spice", "Cross Cuisine Spice"),
    // Bad Gifts
    AxisSpectrum("Re-gift", "Stow Away"),
    AxisSpectrum("Not for me", "Cheap"),
    // Naps
    AxisSpectrum("Ideal Nap Length", "Horrible Nap Length"),
    AxisSpectrum("Good Time for a Nap", "Bad Time for a Nap"),
    // New Years Reflection
    AxisSpectrum("Unlikely to Work", "Likely to Work"),
    AxisSpectrum(
        "Take With You Into New Year",
        "Getting Rid Of In The New Year",
    ),
    // Year Recap
    AxisSpectrum("Best of the Year", "Worst of the Year"),
    AxisSpectrum("Has Consensus", "Debatable"),
    // New Years Forgetting
    AxisSpectrum("Will Be Forgotten", "Will be Remembered"),
    AxisSpectrum("Featured on the News", "No Media Coverage"),
    // Problems
    AxisSpectrum("Arts", "Sciences"),
    AxisSpectrum("Only adults can do/solve it", "A child can do/solve it"),
    // Hat / Bumper Sticker
    AxisSpectrum("Cool", "Cheugy"),
    AxisSpectrum("Wear it on a hat", "Stick it as a sticker"),
    // AxisSpectrum("Favorite in a Snack Mix", "Least Favorite in a Snack Mix"),
    // AxisSpectrum("Politically Aligned to Cluegiver", "Similar Sense of Humor to Cluegiver"),
    // Holiday Cheer
    // AxisSpectrum("", ""),
    // AxisSpectrum("Spreads Holiday Cheer", "Makes you roll your eyes"),
    //
    // Christmas Cookies
    // AxisSpectrum("", "Favorite Holiday Cookie"),
    // AxisSpectrum("Soft", "Crisp"),
    // High bar / Low bar

    // AxisSpectrum("Insufficient", "Excessive"),
    // love languages

    // trivia
    // AxisSpectrum("Extraneous Detail", "Useful to Know"),
    // AxisSpectrum("In an online recipe", ""),

    // AxisSpectrum(
    //     "Language I want to learn",
    //     "Language I want to ",
    // ),
    // AxisSpectrum("Could be a phrase in a song", "Could be a phrase in a poem",),
    // AxisSpectrum(
    //     "Embarrassing Nickname",
    //     "Cool Nickname",
    // ),
    // AxisSpectrum(
    //     "Tomorrow",
    //     "Today",
    // ),

    // // Dating
    // AxisSpectrum(
    //     "Would not match with",
    //     "Would match with",
    // ),
    // AxisSpectrum(
    //     "Dating App Green Flag",
    //     "Dating App Red Flag",
    // ),

    //AxisSpectrum("See a Doctor", "Deal with at home"),

    // Horror Movies
    // AxisSpectrum("Gorey Horror Movie", "Horror Movie High on Thrills"),
    // AxisSpectrum("Entertaining Watch", ""),

    // AxisSpectrum("Bedroom Wall(Paper/Color)", "Bathroom Wall(Paper/Color)"),

    // Gen AI
    // AxisSpectrum("Would not let Gen AI Do", "Would let Gen AI Do"),
    // AxisSpectrum("Would let a Toddler Do", "Would not let a Toddler Do"),

    // AxisSpectrum("Family Dealbreaker", "Friendship Dealbreaker"),
    // AxisSpectrum("First Date Dealbreaker", ""),

    // AxisSpectrum("Grosses People Out", "Spreads Germs"),

    //AxisSpectrum("Common Aspiration", "Aspiration of Clue Giver"),
    // Jokes
    // AxisSpectrum("Overdone Joke", "Clever Joke"),
    // AxisSpectrum("Not Funny", "Causes Groans"),

    // AxisSpectrum("Must Reserve Long in Advance",
    //     "Can Walk In and Immediately get Serviced"),
    // AxisSpectrum("Moist", "Juicy"),

    // Truth and Lies
    // AxisSpectrum("Truth", "Lie"),
    // AxisSpectrum("Would Be Doubled Checked In Conversation", "Would Not Be Fact Checked"),
];
