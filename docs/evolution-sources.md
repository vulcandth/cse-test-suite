# Evolution levels

The [level tests](../tests/battles/evolution/level.rs) give each species a real knockout one point short of the next level. Each row checks one level early, at the listed level, one level later and with Everstone at the threshold. Other [evolution methods](sources.md#evolution) have separate tests.

The links identify the species article on the Japanese Pokémon Wiki and the revision in the [1 June 2025 archive](https://archive.org/details/wiki-wiki.xn--rckteqa2e.com_w-20250601). The level and target in each article agree with the [Emerald table](https://github.com/pret/pokeemerald/blob/d2e25d26edb99e4341377c8c42af1c41e452a635/src/data/pokemon/evolution.h). The 83 Kanto and Johto rows also passed on [original Crystal](https://github.com/pret/pokecrystal/blob/d3fbbe803e2f899c4edb16090cee2b746ccbf42c/engine/pokemon/evolve.asm) in all four conditions. The suite uses CSE’s species indexes, including Combusken at 256.

## Kanto

[Kanto checks](../tests/battles/evolution/level/kanto.rs) run on Core and Gen3.

| Species | Level | Evolves into | Article and revision |
| --- | --- | --- | --- |
| `BULBASAUR` | 16 | `IVYSAUR` | [フシギダネ](https://wiki.pokemonwiki.com/wiki/フシギダネ) 737777 |
| `IVYSAUR` | 32 | `VENUSAUR` | [フシギソウ](https://wiki.pokemonwiki.com/wiki/フシギソウ) 737779 |
| `CHARMANDER` | 16 | `CHARMELEON` | [ヒトカゲ](https://wiki.pokemonwiki.com/wiki/ヒトカゲ) 738024 |
| `CHARMELEON` | 36 | `CHARIZARD` | [リザード](https://wiki.pokemonwiki.com/wiki/リザード) 737795 |
| `SQUIRTLE` | 16 | `WARTORTLE` | [ゼニガメ](https://wiki.pokemonwiki.com/wiki/ゼニガメ) 737945 |
| `WARTORTLE` | 36 | `BLASTOISE` | [カメール](https://wiki.pokemonwiki.com/wiki/カメール) 737946 |
| `CATERPIE` | 7 | `METAPOD` | [キャタピー](https://wiki.pokemonwiki.com/wiki/キャタピー) 720652 |
| `METAPOD` | 10 | `BUTTERFREE` | [トランセル](https://wiki.pokemonwiki.com/wiki/トランセル) 737282 |
| `WEEDLE` | 7 | `KAKUNA` | [ビードル](https://wiki.pokemonwiki.com/wiki/ビードル) 717092 |
| `KAKUNA` | 10 | `BEEDRILL` | [コクーン](https://wiki.pokemonwiki.com/wiki/コクーン) 737284 |
| `PIDGEY` | 18 | `PIDGEOTTO` | [ポッポ](https://wiki.pokemonwiki.com/wiki/ポッポ) 739030 |
| `PIDGEOTTO` | 36 | `PIDGEOT` | [ピジョン](https://wiki.pokemonwiki.com/wiki/ピジョン) 739031 |
| `RATTATA` | 20 | `RATICATE` | [コラッタ](https://wiki.pokemonwiki.com/wiki/コラッタ) 737338 |
| `SPEAROW` | 20 | `FEAROW` | [オニスズメ](https://wiki.pokemonwiki.com/wiki/オニスズメ) 717100 |
| `EKANS` | 22 | `ARBOK` | [アーボ](https://wiki.pokemonwiki.com/wiki/アーボ) 717103 |
| `SANDSHREW` | 22 | `SANDSLASH` | [サンド](https://wiki.pokemonwiki.com/wiki/サンド) 737618 |
| `NIDORAN_F` | 16 | `NIDORINA` | [ニドラン♀](https://wiki.pokemonwiki.com/wiki/ニドラン♀) 739033 |
| `NIDORAN_M` | 16 | `NIDORINO` | [ニドラン♂](https://wiki.pokemonwiki.com/wiki/ニドラン♂) 739035 |
| `ZUBAT` | 22 | `GOLBAT` | [ズバット](https://wiki.pokemonwiki.com/wiki/ズバット) 737490 |
| `ODDISH` | 21 | `GLOOM` | [ナゾノクサ](https://wiki.pokemonwiki.com/wiki/ナゾノクサ) 739037 |
| `PARAS` | 24 | `PARASECT` | [パラス](https://wiki.pokemonwiki.com/wiki/パラス) 737529 |
| `VENONAT` | 31 | `VENOMOTH` | [コンパン](https://wiki.pokemonwiki.com/wiki/コンパン) 737619 |
| `DIGLETT` | 26 | `DUGTRIO` | [ディグダ](https://wiki.pokemonwiki.com/wiki/ディグダ) 718567 |
| `MEOWTH` | 28 | `PERSIAN` | [ニャース](https://wiki.pokemonwiki.com/wiki/ニャース) 722420 |
| `PSYDUCK` | 33 | `GOLDUCK` | [コダック](https://wiki.pokemonwiki.com/wiki/コダック) 738475 |
| `MANKEY` | 28 | `PRIMEAPE` | [マンキー](https://wiki.pokemonwiki.com/wiki/マンキー) 717137 |
| `POLIWAG` | 25 | `POLIWHIRL` | [ニョロモ](https://wiki.pokemonwiki.com/wiki/ニョロモ) 727092 |
| `ABRA` | 16 | `KADABRA` | [ケーシィ](https://wiki.pokemonwiki.com/wiki/ケーシィ) 739061 |
| `MACHOP` | 28 | `MACHOKE` | [ワンリキー](https://wiki.pokemonwiki.com/wiki/ワンリキー) 739064 |
| `BELLSPROUT` | 21 | `WEEPINBELL` | [マダツボミ](https://wiki.pokemonwiki.com/wiki/マダツボミ) 739069 |
| `TENTACOOL` | 30 | `TENTACRUEL` | [メノクラゲ](https://wiki.pokemonwiki.com/wiki/メノクラゲ) 717154 |
| `GEODUDE` | 25 | `GRAVELER` | [イシツブテ](https://wiki.pokemonwiki.com/wiki/イシツブテ) 737586 |
| `PONYTA` | 40 | `RAPIDASH` | [ポニータ](https://wiki.pokemonwiki.com/wiki/ポニータ) 737588 |
| `SLOWPOKE` | 37 | `SLOWBRO` | [ヤドン](https://wiki.pokemonwiki.com/wiki/ヤドン) 737598 |
| `MAGNEMITE` | 30 | `MAGNETON` | [コイル](https://wiki.pokemonwiki.com/wiki/コイル) 739351 |
| `DODUO` | 31 | `DODRIO` | [ドードー](https://wiki.pokemonwiki.com/wiki/ドードー) 737602 |
| `SEEL` | 34 | `DEWGONG` | [パウワウ](https://wiki.pokemonwiki.com/wiki/パウワウ) 717609 |
| `GRIMER` | 38 | `MUK` | [ベトベター](https://wiki.pokemonwiki.com/wiki/ベトベター) 737605 |
| `GASTLY` | 25 | `HAUNTER` | [ゴース](https://wiki.pokemonwiki.com/wiki/ゴース) 739074 |
| `DROWZEE` | 26 | `HYPNO` | [スリープ](https://wiki.pokemonwiki.com/wiki/スリープ) 737689 |
| `KRABBY` | 28 | `KINGLER` | [クラブ](https://wiki.pokemonwiki.com/wiki/クラブ) 727073 |
| `VOLTORB` | 30 | `ELECTRODE` | [ビリリダマ](https://wiki.pokemonwiki.com/wiki/ビリリダマ) 727139 |
| `CUBONE` | 28 | `MAROWAK` | [カラカラ](https://wiki.pokemonwiki.com/wiki/カラカラ) 737694 |
| `KOFFING` | 35 | `WEEZING` | [ドガース](https://wiki.pokemonwiki.com/wiki/ドガース) 737763 |
| `RHYHORN` | 42 | `RHYDON` | [サイホーン](https://wiki.pokemonwiki.com/wiki/サイホーン) 727102 |
| `HORSEA` | 32 | `SEADRA` | [タッツー](https://wiki.pokemonwiki.com/wiki/タッツー) 717201 |
| `GOLDEEN` | 33 | `SEAKING` | [トサキント](https://wiki.pokemonwiki.com/wiki/トサキント) 727122 |
| `MAGIKARP` | 20 | `GYARADOS` | [コイキング](https://wiki.pokemonwiki.com/wiki/コイキング) 738062 |
| `OMANYTE` | 40 | `OMASTAR` | [オムナイト](https://wiki.pokemonwiki.com/wiki/オムナイト) 717225 |
| `KABUTO` | 40 | `KABUTOPS` | [カブト](https://wiki.pokemonwiki.com/wiki/カブト) 717333 |
| `DRATINI` | 30 | `DRAGONAIR` | [ミニリュウ](https://wiki.pokemonwiki.com/wiki/ミニリュウ) 736465 |
| `DRAGONAIR` | 55 | `DRAGONITE` | [ハクリュー](https://wiki.pokemonwiki.com/wiki/ハクリュー) 727128 |

## Johto

[Johto checks](../tests/battles/evolution/level/johto.rs) run on Core and Gen3.

| Species | Level | Evolves into | Article and revision |
| --- | --- | --- | --- |
| `CHIKORITA` | 16 | `BAYLEEF` | [チコリータ](https://wiki.pokemonwiki.com/wiki/チコリータ) 726732 |
| `BAYLEEF` | 32 | `MEGANIUM` | [ベイリーフ](https://wiki.pokemonwiki.com/wiki/ベイリーフ) 737670 |
| `CYNDAQUIL` | 14 | `QUILAVA` | [ヒノアラシ](https://wiki.pokemonwiki.com/wiki/ヒノアラシ) 726733 |
| `QUILAVA` | 36 | `TYPHLOSION` | [マグマラシ](https://wiki.pokemonwiki.com/wiki/マグマラシ) 701021 |
| `TOTODILE` | 18 | `CROCONAW` | [ワニノコ](https://wiki.pokemonwiki.com/wiki/ワニノコ) 726731 |
| `CROCONAW` | 30 | `FERALIGATR` | [アリゲイツ](https://wiki.pokemonwiki.com/wiki/アリゲイツ) 719050 |
| `SENTRET` | 15 | `FURRET` | [オタチ](https://wiki.pokemonwiki.com/wiki/オタチ) 737833 |
| `HOOTHOOT` | 20 | `NOCTOWL` | [ホーホー](https://wiki.pokemonwiki.com/wiki/ホーホー) 737835 |
| `LEDYBA` | 18 | `LEDIAN` | [レディバ](https://wiki.pokemonwiki.com/wiki/レディバ) 737879 |
| `SPINARAK` | 22 | `ARIADOS` | [イトマル](https://wiki.pokemonwiki.com/wiki/イトマル) 737881 |
| `CHINCHOU` | 27 | `LANTURN` | [チョンチー](https://wiki.pokemonwiki.com/wiki/チョンチー) 718420 |
| `NATU` | 25 | `XATU` | [ネイティ](https://wiki.pokemonwiki.com/wiki/ネイティ) 737883 |
| `MAREEP` | 15 | `FLAAFFY` | [メリープ](https://wiki.pokemonwiki.com/wiki/メリープ) 727152 |
| `FLAAFFY` | 30 | `AMPHAROS` | [モココ](https://wiki.pokemonwiki.com/wiki/モココ) 739104 |
| `MARILL` | 18 | `AZUMARILL` | [マリル](https://wiki.pokemonwiki.com/wiki/マリル) 727232 |
| `HOPPIP` | 18 | `SKIPLOOM` | [ハネッコ](https://wiki.pokemonwiki.com/wiki/ハネッコ) 717369 |
| `SKIPLOOM` | 27 | `JUMPLUFF` | [ポポッコ](https://wiki.pokemonwiki.com/wiki/ポポッコ) 727149 |
| `WOOPER` | 20 | `QUAGSIRE` | [ウパー](https://wiki.pokemonwiki.com/wiki/ウパー) 738068 |
| `PINECO` | 31 | `FORRETRESS` | [クヌギダマ](https://wiki.pokemonwiki.com/wiki/クヌギダマ) 738034 |
| `SNUBBULL` | 23 | `GRANBULL` | [ブルー](https://wiki.pokemonwiki.com/wiki/ブルー) 738133 |
| `TEDDIURSA` | 30 | `URSARING` | [ヒメグマ](https://wiki.pokemonwiki.com/wiki/ヒメグマ) 719057 |
| `SLUGMA` | 38 | `MAGCARGO` | [マグマッグ](https://wiki.pokemonwiki.com/wiki/マグマッグ) 738044 |
| `SWINUB` | 33 | `PILOSWINE` | [ウリムー](https://wiki.pokemonwiki.com/wiki/ウリムー) 738139 |
| `REMORAID` | 25 | `OCTILLERY` | [テッポウオ](https://wiki.pokemonwiki.com/wiki/テッポウオ) 714601 |
| `HOUNDOUR` | 24 | `HOUNDOOM` | [デルビル](https://wiki.pokemonwiki.com/wiki/デルビル) 738208 |
| `PHANPY` | 25 | `DONPHAN` | [ゴマゾウ](https://wiki.pokemonwiki.com/wiki/ゴマゾウ) 727244 |
| `SMOOCHUM` | 30 | `JYNX` | [ムチュール](https://wiki.pokemonwiki.com/wiki/ムチュール) 737822 |
| `ELEKID` | 30 | `ELECTABUZZ` | [エレキッド](https://wiki.pokemonwiki.com/wiki/エレキッド) 714554 |
| `MAGBY` | 30 | `MAGMAR` | [ブビィ](https://wiki.pokemonwiki.com/wiki/ブビィ) 714251 |
| `LARVITAR` | 30 | `PUPITAR` | [ヨーギラス](https://wiki.pokemonwiki.com/wiki/ヨーギラス) 738216 |
| `PUPITAR` | 55 | `TYRANITAR` | [サナギラス](https://wiki.pokemonwiki.com/wiki/サナギラス) 738217 |

## Hoenn

[Hoenn checks](../tests/battles/evolution/level/hoenn.rs) run on Gen3.

| Species | Level | Evolves into | Article and revision |
| --- | --- | --- | --- |
| `TREECKO` | 16 | `GROVYLE` | [キモリ](https://wiki.pokemonwiki.com/wiki/キモリ) 703056 |
| `GROVYLE` | 36 | `SCEPTILE` | [ジュプトル](https://wiki.pokemonwiki.com/wiki/ジュプトル) 701850 |
| `TORCHIC` | 16 | `COMBUSKEN` | [アチャモ](https://wiki.pokemonwiki.com/wiki/アチャモ) 717366 |
| `COMBUSKEN` | 36 | `BLAZIKEN` | [ワカシャモ](https://wiki.pokemonwiki.com/wiki/ワカシャモ) 713517 |
| `MUDKIP` | 16 | `MARSHTOMP` | [ミズゴロウ](https://wiki.pokemonwiki.com/wiki/ミズゴロウ) 713524 |
| `MARSHTOMP` | 36 | `SWAMPERT` | [ヌマクロー](https://wiki.pokemonwiki.com/wiki/ヌマクロー) 713525 |
| `POOCHYENA` | 18 | `MIGHTYENA` | [ポチエナ](https://wiki.pokemonwiki.com/wiki/ポチエナ) 738211 |
| `ZIGZAGOON` | 20 | `LINOONE` | [ジグザグマ](https://wiki.pokemonwiki.com/wiki/ジグザグマ) 708498 |
| `SILCOON` | 10 | `BEAUTIFLY` | [カラサリス](https://wiki.pokemonwiki.com/wiki/カラサリス) 739151 |
| `CASCOON` | 10 | `DUSTOX` | [マユルド](https://wiki.pokemonwiki.com/wiki/マユルド) 739153 |
| `LOTAD` | 14 | `LOMBRE` | [ハスボー](https://wiki.pokemonwiki.com/wiki/ハスボー) 727130 |
| `SEEDOT` | 14 | `NUZLEAF` | [タネボー](https://wiki.pokemonwiki.com/wiki/タネボー) 727112 |
| `TAILLOW` | 22 | `SWELLOW` | [スバメ](https://wiki.pokemonwiki.com/wiki/スバメ) 718522 |
| `WINGULL` | 25 | `PELIPPER` | [キャモメ](https://wiki.pokemonwiki.com/wiki/キャモメ) 738157 |
| `RALTS` | 20 | `KIRLIA` | [ラルトス](https://wiki.pokemonwiki.com/wiki/ラルトス) 718266 |
| `KIRLIA` | 30 | `GARDEVOIR` | [キルリア](https://wiki.pokemonwiki.com/wiki/キルリア) 739122 |
| `SURSKIT` | 22 | `MASQUERAIN` | [アメタマ](https://wiki.pokemonwiki.com/wiki/アメタマ) 733903 |
| `SHROOMISH` | 23 | `BRELOOM` | [キノココ](https://wiki.pokemonwiki.com/wiki/キノココ) 737531 |
| `SLAKOTH` | 18 | `VIGOROTH` | [ナマケロ](https://wiki.pokemonwiki.com/wiki/ナマケロ) 739191 |
| `VIGOROTH` | 36 | `SLAKING` | [ヤルキモノ](https://wiki.pokemonwiki.com/wiki/ヤルキモノ) 739192 |
| `NINCADA` | 20 | `NINJASK` | [ツチニン](https://wiki.pokemonwiki.com/wiki/ツチニン) 718523 |
| `WHISMUR` | 20 | `LOUDRED` | [ゴニョニョ](https://wiki.pokemonwiki.com/wiki/ゴニョニョ) 739349 |
| `LOUDRED` | 40 | `EXPLOUD` | [ドゴーム](https://wiki.pokemonwiki.com/wiki/ドゴーム) 739254 |
| `MAKUHITA` | 24 | `HARIYAMA` | [マクノシタ](https://wiki.pokemonwiki.com/wiki/マクノシタ) 738246 |
| `ARON` | 32 | `LAIRON` | [ココドラ](https://wiki.pokemonwiki.com/wiki/ココドラ) 739274 |
| `LAIRON` | 42 | `AGGRON` | [コドラ](https://wiki.pokemonwiki.com/wiki/コドラ) 739275 |
| `MEDITITE` | 37 | `MEDICHAM` | [アサナン](https://wiki.pokemonwiki.com/wiki/アサナン) 738248 |
| `ELECTRIKE` | 26 | `MANECTRIC` | [ラクライ](https://wiki.pokemonwiki.com/wiki/ラクライ) 738508 |
| `GULPIN` | 26 | `SWALOT` | [ゴクリン](https://wiki.pokemonwiki.com/wiki/ゴクリン) 738535 |
| `CARVANHA` | 30 | `SHARPEDO` | [キバニア](https://wiki.pokemonwiki.com/wiki/キバニア) 738954 |
| `WAILMER` | 40 | `WAILORD` | [ホエルコ](https://wiki.pokemonwiki.com/wiki/ホエルコ) 708017 |
| `NUMEL` | 33 | `CAMERUPT` | [ドンメル](https://wiki.pokemonwiki.com/wiki/ドンメル) 738549 |
| `SPOINK` | 32 | `GRUMPIG` | [バネブー](https://wiki.pokemonwiki.com/wiki/バネブー) 738551 |
| `TRAPINCH` | 35 | `VIBRAVA` | [ナックラー](https://wiki.pokemonwiki.com/wiki/ナックラー) 739289 |
| `VIBRAVA` | 45 | `FLYGON` | [ビブラーバ](https://wiki.pokemonwiki.com/wiki/ビブラーバ) 739290 |
| `CACNEA` | 32 | `CACTURNE` | [サボネア](https://wiki.pokemonwiki.com/wiki/サボネア) 738563 |
| `SWABLU` | 35 | `ALTARIA` | [チルット](https://wiki.pokemonwiki.com/wiki/チルット) 738571 |
| `BARBOACH` | 30 | `WHISCASH` | [ドジョッチ](https://wiki.pokemonwiki.com/wiki/ドジョッチ) 738714 |
| `CORPHISH` | 30 | `CRAWDAUNT` | [ヘイガニ](https://wiki.pokemonwiki.com/wiki/ヘイガニ) 714550 |
| `BALTOY` | 36 | `CLAYDOL` | [ヤジロン](https://wiki.pokemonwiki.com/wiki/ヤジロン) 738957 |
| `LILEEP` | 40 | `CRADILY` | [リリーラ](https://wiki.pokemonwiki.com/wiki/リリーラ) 719176 |
| `ANORITH` | 40 | `ARMALDO` | [アノプス](https://wiki.pokemonwiki.com/wiki/アノプス) 719177 |
| `SHUPPET` | 37 | `BANETTE` | [カゲボウズ](https://wiki.pokemonwiki.com/wiki/カゲボウズ) 738746 |
| `DUSKULL` | 37 | `DUSCLOPS` | [ヨマワル](https://wiki.pokemonwiki.com/wiki/ヨマワル) 727156 |
| `WYNAUT` | 15 | `WOBBUFFET` | [ソーナノ](https://wiki.pokemonwiki.com/wiki/ソーナノ) 717353 |
| `SNORUNT` | 42 | `GLALIE` | [ユキワラシ](https://wiki.pokemonwiki.com/wiki/ユキワラシ) 738045 |
| `SPHEAL` | 32 | `SEALEO` | [タマザラシ](https://wiki.pokemonwiki.com/wiki/タマザラシ) 727113 |
| `SEALEO` | 44 | `WALREIN` | [トドグラー](https://wiki.pokemonwiki.com/wiki/トドグラー) 727124 |
| `BAGON` | 30 | `SHELGON` | [タツベイ](https://wiki.pokemonwiki.com/wiki/タツベイ) 739296 |
| `SHELGON` | 50 | `SALAMENCE` | [コモルー](https://wiki.pokemonwiki.com/wiki/コモルー) 739297 |
| `BELDUM` | 20 | `METANG` | [ダンバル](https://wiki.pokemonwiki.com/wiki/ダンバル) 739299 |
| `METANG` | 45 | `METAGROSS` | [メタング](https://wiki.pokemonwiki.com/wiki/メタング) 738829 |
