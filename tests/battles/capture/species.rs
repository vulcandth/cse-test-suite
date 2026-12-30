//! Full HP at level 5 keeps both 3M and 2H below 256, even for
//! Blissey. Both generations should give floor(base rate / 3).
//! The values are independent of the CSE builds. See docs/sources.md.
use super::*;

fn check(species: Species, base: u8) -> Result<()> {
    let mut b = Battle::builder(lead(), mon(species, [SPLASH]).level(5))
        .wild()
        .bag([(POKE_BALL, 1)])
        .start()?;
    assert_eq!(b.opponent().species, species);
    assert!(b.seen(species)?);
    let raw = b.emulator().byte("wEnemyMonCatchRate")?;
    let t = b.turn(use_item(POKE_BALL), SPLASH)?;
    let modified = t.capture.expect("throw").rate.expect("ordinary ball");
    assert_eq!((raw, modified), (base, base / 3));
    Ok(())
}
macro_rules! species {
    ($($name:ident, $species:ident, $base:expr;)+) => {
        $(
            #[test]
            fn $name() -> Result<()> { check($species, $base) }
        )+
    };
}
mod kanto {
    use super::*;
    gen3_regression! {
        "Gen3 uses a different base catch rate. See docs/regressions.md.",
        #[test]
        fn raticate() -> Result<()> { check(RATICATE, if crate::GEN==2 {90} else {127}) }
    }
    species! {
        bulbasaur, BULBASAUR, 45;
        ivysaur, IVYSAUR, 45;
        venusaur, VENUSAUR, 45;
        charmander, CHARMANDER, 45;
        charmeleon, CHARMELEON, 45;
        charizard, CHARIZARD, 45;
        squirtle, SQUIRTLE, 45;
        wartortle, WARTORTLE, 45;
        blastoise, BLASTOISE, 45;
        caterpie, CATERPIE, 255;
        metapod, METAPOD, 120;
        butterfree, BUTTERFREE, 45;
        weedle, WEEDLE, 255;
        kakuna, KAKUNA, 120;
        beedrill, BEEDRILL, 45;
        pidgey, PIDGEY, 255;
        pidgeotto, PIDGEOTTO, 120;
        pidgeot, PIDGEOT, 45;
        rattata, RATTATA, 255;
        spearow, SPEAROW, 255;
        fearow, FEAROW, 90;
        ekans, EKANS, 255;
        arbok, ARBOK, 90;
        pikachu, PIKACHU, 190;
        raichu, RAICHU, 75;
        sandshrew, SANDSHREW, 255;
        sandslash, SANDSLASH, 90;
        nidoran_f, NIDORAN_F, 235;
        nidorina, NIDORINA, 120;
        nidoqueen, NIDOQUEEN, 45;
        nidoran_m, NIDORAN_M, 235;
        nidorino, NIDORINO, 120;
        nidoking, NIDOKING, 45;
        clefairy, CLEFAIRY, 150;
        clefable, CLEFABLE, 25;
        vulpix, VULPIX, 190;
        ninetales, NINETALES, 75;
        jigglypuff, JIGGLYPUFF, 170;
        wigglytuff, WIGGLYTUFF, 50;
        zubat, ZUBAT, 255;
        golbat, GOLBAT, 90;
        oddish, ODDISH, 255;
        gloom, GLOOM, 120;
        vileplume, VILEPLUME, 45;
        paras, PARAS, 190;
        parasect, PARASECT, 75;
        venonat, VENONAT, 190;
        venomoth, VENOMOTH, 75;
        diglett, DIGLETT, 255;
        dugtrio, DUGTRIO, 50;
        meowth, MEOWTH, 255;
        persian, PERSIAN, 90;
        psyduck, PSYDUCK, 190;
        golduck, GOLDUCK, 75;
        mankey, MANKEY, 190;
        primeape, PRIMEAPE, 75;
        growlithe, GROWLITHE, 190;
        arcanine, ARCANINE, 75;
        poliwag, POLIWAG, 255;
        poliwhirl, POLIWHIRL, 120;
        poliwrath, POLIWRATH, 45;
        abra, ABRA, 200;
        kadabra, KADABRA, 100;
        alakazam, ALAKAZAM, 50;
        machop, MACHOP, 180;
        machoke, MACHOKE, 90;
        machamp, MACHAMP, 45;
        bellsprout, BELLSPROUT, 255;
        weepinbell, WEEPINBELL, 120;
        victreebel, VICTREEBEL, 45;
        tentacool, TENTACOOL, 190;
        tentacruel, TENTACRUEL, 60;
        geodude, GEODUDE, 255;
        graveler, GRAVELER, 120;
        golem, GOLEM, 45;
        ponyta, PONYTA, 190;
        rapidash, RAPIDASH, 60;
        slowpoke, SLOWPOKE, 190;
        slowbro, SLOWBRO, 75;
        magnemite, MAGNEMITE, 190;
        magneton, MAGNETON, 60;
        farfetch_d, FARFETCH_D, 45;
        doduo, DODUO, 190;
        dodrio, DODRIO, 45;
        seel, SEEL, 190;
        dewgong, DEWGONG, 75;
        grimer, GRIMER, 190;
        muk, MUK, 75;
        shellder, SHELLDER, 190;
        cloyster, CLOYSTER, 60;
        gastly, GASTLY, 190;
        haunter, HAUNTER, 90;
        gengar, GENGAR, 45;
        onix, ONIX, 45;
        drowzee, DROWZEE, 190;
        hypno, HYPNO, 75;
        krabby, KRABBY, 225;
        kingler, KINGLER, 60;
        voltorb, VOLTORB, 190;
        electrode, ELECTRODE, 60;
        exeggcute, EXEGGCUTE, 90;
        exeggutor, EXEGGUTOR, 45;
        cubone, CUBONE, 190;
        marowak, MAROWAK, 75;
        hitmonlee, HITMONLEE, 45;
        hitmonchan, HITMONCHAN, 45;
        lickitung, LICKITUNG, 45;
        koffing, KOFFING, 190;
        weezing, WEEZING, 60;
        rhyhorn, RHYHORN, 120;
        rhydon, RHYDON, 60;
        chansey, CHANSEY, 30;
        tangela, TANGELA, 45;
        kangaskhan, KANGASKHAN, 45;
        horsea, HORSEA, 225;
        seadra, SEADRA, 75;
        goldeen, GOLDEEN, 225;
        seaking, SEAKING, 60;
        staryu, STARYU, 225;
        starmie, STARMIE, 60;
        mr_mime, MR__MIME, 45;
        scyther, SCYTHER, 45;
        jynx, JYNX, 45;
        electabuzz, ELECTABUZZ, 45;
        magmar, MAGMAR, 45;
        pinsir, PINSIR, 45;
        tauros, TAUROS, 45;
        magikarp, MAGIKARP, 255;
        gyarados, GYARADOS, 45;
        lapras, LAPRAS, 45;
        ditto, DITTO, 35;
        eevee, EEVEE, 45;
        vaporeon, VAPOREON, 45;
        jolteon, JOLTEON, 45;
        flareon, FLAREON, 45;
        porygon, PORYGON, 45;
        omanyte, OMANYTE, 45;
        omastar, OMASTAR, 45;
        kabuto, KABUTO, 45;
        kabutops, KABUTOPS, 45;
        aerodactyl, AERODACTYL, 45;
        snorlax, SNORLAX, 25;
        articuno, ARTICUNO, 3;
        zapdos, ZAPDOS, 3;
        moltres, MOLTRES, 3;
        dratini, DRATINI, 45;
        dragonair, DRAGONAIR, 45;
        dragonite, DRAGONITE, 45;
        mewtwo, MEWTWO, 3;
        mew, MEW, 45;
    }
}
mod johto {
    use super::*;
    species! {
        chikorita, CHIKORITA, 45;
        bayleef, BAYLEEF, 45;
        meganium, MEGANIUM, 45;
        cyndaquil, CYNDAQUIL, 45;
        quilava, QUILAVA, 45;
        typhlosion, TYPHLOSION, 45;
        totodile, TOTODILE, 45;
        croconaw, CROCONAW, 45;
        feraligatr, FERALIGATR, 45;
        sentret, SENTRET, 255;
        furret, FURRET, 90;
        hoothoot, HOOTHOOT, 255;
        noctowl, NOCTOWL, 90;
        ledyba, LEDYBA, 255;
        ledian, LEDIAN, 90;
        spinarak, SPINARAK, 255;
        ariados, ARIADOS, 90;
        crobat, CROBAT, 90;
        chinchou, CHINCHOU, 190;
        lanturn, LANTURN, 75;
        pichu, PICHU, 190;
        cleffa, CLEFFA, 150;
        igglybuff, IGGLYBUFF, 170;
        togepi, TOGEPI, 190;
        togetic, TOGETIC, 75;
        natu, NATU, 190;
        xatu, XATU, 75;
        mareep, MAREEP, 235;
        flaaffy, FLAAFFY, 120;
        ampharos, AMPHAROS, 45;
        bellossom, BELLOSSOM, 45;
        marill, MARILL, 190;
        azumarill, AZUMARILL, 75;
        sudowoodo, SUDOWOODO, 65;
        politoed, POLITOED, 45;
        hoppip, HOPPIP, 255;
        skiploom, SKIPLOOM, 120;
        jumpluff, JUMPLUFF, 45;
        aipom, AIPOM, 45;
        sunkern, SUNKERN, 235;
        sunflora, SUNFLORA, 120;
        yanma, YANMA, 75;
        wooper, WOOPER, 255;
        quagsire, QUAGSIRE, 90;
        espeon, ESPEON, 45;
        umbreon, UMBREON, 45;
        murkrow, MURKROW, 30;
        slowking, SLOWKING, 70;
        misdreavus, MISDREAVUS, 45;
        unown, UNOWN, 225;
        wobbuffet, WOBBUFFET, 45;
        girafarig, GIRAFARIG, 60;
        pineco, PINECO, 190;
        forretress, FORRETRESS, 75;
        dunsparce, DUNSPARCE, 190;
        gligar, GLIGAR, 60;
        steelix, STEELIX, 25;
        snubbull, SNUBBULL, 190;
        granbull, GRANBULL, 75;
        qwilfish, QWILFISH, 45;
        scizor, SCIZOR, 25;
        shuckle, SHUCKLE, 190;
        heracross, HERACROSS, 45;
        sneasel, SNEASEL, 60;
        teddiursa, TEDDIURSA, 120;
        ursaring, URSARING, 60;
        slugma, SLUGMA, 190;
        magcargo, MAGCARGO, 75;
        swinub, SWINUB, 225;
        piloswine, PILOSWINE, 75;
        corsola, CORSOLA, 60;
        remoraid, REMORAID, 190;
        octillery, OCTILLERY, 75;
        delibird, DELIBIRD, 45;
        mantine, MANTINE, 25;
        skarmory, SKARMORY, 25;
        houndour, HOUNDOUR, 120;
        houndoom, HOUNDOOM, 45;
        kingdra, KINGDRA, 45;
        phanpy, PHANPY, 120;
        donphan, DONPHAN, 60;
        porygon2, PORYGON2, 45;
        stantler, STANTLER, 45;
        smeargle, SMEARGLE, 45;
        tyrogue, TYROGUE, 75;
        hitmontop, HITMONTOP, 45;
        smoochum, SMOOCHUM, 45;
        elekid, ELEKID, 45;
        magby, MAGBY, 45;
        miltank, MILTANK, 45;
        blissey, BLISSEY, 30;
        raikou, RAIKOU, 3;
        entei, ENTEI, 3;
        suicune, SUICUNE, 3;
        larvitar, LARVITAR, 45;
        pupitar, PUPITAR, 45;
        tyranitar, TYRANITAR, 45;
        lugia, LUGIA, 3;
        ho_oh, HO_OH, 3;
        celebi, CELEBI, 45;
    }
}
gen3_only! {
    mod hoenn {
        use super::*;
        gen3_regression! {
            "Gen3 uses a different base catch rate. See docs/regressions.md.",
            #[test]
            fn kyogre() -> Result<()> { check(KYOGRE, 5) }
        }
        gen3_regression! {
            "Gen3 uses a different base catch rate. See docs/regressions.md.",
            #[test]
            fn groudon() -> Result<()> { check(GROUDON, 5) }
        }
        species! {
            treecko, TREECKO, 45;
            grovyle, GROVYLE, 45;
            sceptile, SCEPTILE, 45;
            torchic, TORCHIC, 45;
            combusken, COMBUSKEN, 45;
            blaziken, BLAZIKEN, 45;
            mudkip, MUDKIP, 45;
            marshtomp, MARSHTOMP, 45;
            swampert, SWAMPERT, 45;
            poochyena, POOCHYENA, 255;
            mightyena, MIGHTYENA, 127;
            zigzagoon, ZIGZAGOON, 255;
            linoone, LINOONE, 90;
            wurmple, WURMPLE, 255;
            silcoon, SILCOON, 120;
            beautifly, BEAUTIFLY, 45;
            cascoon, CASCOON, 120;
            dustox, DUSTOX, 45;
            lotad, LOTAD, 255;
            lombre, LOMBRE, 120;
            ludicolo, LUDICOLO, 45;
            seedot, SEEDOT, 255;
            nuzleaf, NUZLEAF, 120;
            shiftry, SHIFTRY, 45;
            taillow, TAILLOW, 200;
            swellow, SWELLOW, 45;
            wingull, WINGULL, 190;
            pelipper, PELIPPER, 45;
            ralts, RALTS, 235;
            kirlia, KIRLIA, 120;
            gardevoir, GARDEVOIR, 45;
            surskit, SURSKIT, 200;
            masquerain, MASQUERAIN, 75;
            shroomish, SHROOMISH, 255;
            breloom, BRELOOM, 90;
            slakoth, SLAKOTH, 255;
            vigoroth, VIGOROTH, 120;
            slaking, SLAKING, 45;
            nincada, NINCADA, 255;
            ninjask, NINJASK, 120;
            shedinja, SHEDINJA, 45;
            whismur, WHISMUR, 190;
            loudred, LOUDRED, 120;
            exploud, EXPLOUD, 45;
            makuhita, MAKUHITA, 180;
            hariyama, HARIYAMA, 200;
            azurill, AZURILL, 150;
            nosepass, NOSEPASS, 255;
            skitty, SKITTY, 255;
            delcatty, DELCATTY, 60;
            sableye, SABLEYE, 45;
            mawile, MAWILE, 45;
            aron, ARON, 180;
            lairon, LAIRON, 90;
            aggron, AGGRON, 45;
            meditite, MEDITITE, 180;
            medicham, MEDICHAM, 90;
            electrike, ELECTRIKE, 120;
            manectric, MANECTRIC, 45;
            plusle, PLUSLE, 200;
            minun, MINUN, 200;
            volbeat, VOLBEAT, 150;
            illumise, ILLUMISE, 150;
            roselia, ROSELIA, 150;
            gulpin, GULPIN, 225;
            swalot, SWALOT, 75;
            carvanha, CARVANHA, 225;
            sharpedo, SHARPEDO, 60;
            wailmer, WAILMER, 125;
            wailord, WAILORD, 60;
            numel, NUMEL, 255;
            camerupt, CAMERUPT, 150;
            torkoal, TORKOAL, 90;
            spoink, SPOINK, 255;
            grumpig, GRUMPIG, 60;
            spinda, SPINDA, 255;
            trapinch, TRAPINCH, 255;
            vibrava, VIBRAVA, 120;
            flygon, FLYGON, 45;
            cacnea, CACNEA, 190;
            cacturne, CACTURNE, 60;
            swablu, SWABLU, 255;
            altaria, ALTARIA, 45;
            zangoose, ZANGOOSE, 90;
            seviper, SEVIPER, 90;
            lunatone, LUNATONE, 45;
            solrock, SOLROCK, 45;
            barboach, BARBOACH, 190;
            whiscash, WHISCASH, 75;
            corphish, CORPHISH, 205;
            crawdaunt, CRAWDAUNT, 155;
            baltoy, BALTOY, 255;
            claydol, CLAYDOL, 90;
            lileep, LILEEP, 45;
            cradily, CRADILY, 45;
            anorith, ANORITH, 45;
            armaldo, ARMALDO, 45;
            feebas, FEEBAS, 255;
            milotic, MILOTIC, 60;
            castform, CASTFORM, 45;
            kecleon, KECLEON, 200;
            shuppet, SHUPPET, 225;
            banette, BANETTE, 45;
            duskull, DUSKULL, 190;
            dusclops, DUSCLOPS, 90;
            tropius, TROPIUS, 200;
            chimecho, CHIMECHO, 45;
            absol, ABSOL, 30;
            wynaut, WYNAUT, 125;
            snorunt, SNORUNT, 190;
            glalie, GLALIE, 75;
            spheal, SPHEAL, 255;
            sealeo, SEALEO, 120;
            walrein, WALREIN, 45;
            clamperl, CLAMPERL, 255;
            huntail, HUNTAIL, 60;
            gorebyss, GOREBYSS, 60;
            relicanth, RELICANTH, 25;
            luvdisc, LUVDISC, 225;
            bagon, BAGON, 45;
            shelgon, SHELGON, 45;
            salamence, SALAMENCE, 45;
            beldum, BELDUM, 3;
            metang, METANG, 3;
            metagross, METAGROSS, 3;
            regirock, REGIROCK, 3;
            regice, REGICE, 3;
            registeel, REGISTEEL, 3;
            latias, LATIAS, 3;
            latios, LATIOS, 3;
            rayquaza, RAYQUAZA, 3;
            jirachi, JIRACHI, 3;
            deoxys, DEOXYS, 3;
        }
    }
}
