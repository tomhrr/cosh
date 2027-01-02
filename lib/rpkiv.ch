# RPKI validator functions.

: _rpkiv.gsd
    rpkiv state get-storage-dir; / ++;
    ,,

: rpkiv.init
    cwd; cwd var!;

    dup; tals get; tals var; tals !;
    dup; type get; type var; type !;
    dup; name get; name var; name !;
         exec get; exec var; exec !;

    _rpkiv.gsd; name @; ++; dup; mkdir;
    state-dir var; state-dir !;

    state-dir @; /tals ++; dup; mkdir; tals-dir var; tals-dir !;
    tals @; [tals-dir @; cp] for;

    state-dir @; /cache ++; mkdir;
    state-dir @; /output ++; mkdir;
    type @; state-dir @; /type ++; f>;
    exec @; state-dir @; /rpki-validator ++; link;

    name @; rpkiv.cd;
    type @; rpki-client =; if;
        {./rpki-validator -V}/oe; shift; chomp;
        .*?\s+ '' s;
        1 mlist; version f>;
    else; type @; fort =; if;
        {./rpki-validator --version}/oe; shift; chomp;
        .*?\s+ '' s; "[a-zA-Z]*" '' s; \.$ '' s;
        1 mlist; version f>;
    else; type @; routinator =; if;
        {./rpki-validator --version}/oe; shift; chomp;
        .*?\s+ '' s;
        1 mlist; version f>;
        ./version f<; shift; . split; va var!;

        .f enable-aspa var!;
        va @; 0 get; 0 =; if;
            va @; 1 get; 13 >=; if;
                va @; 1 get; 16 <; if;
                    .t enable-aspa !;
                then;
            then;
        then;

        .t to-logfile var!;
        va @; 0 get; 0 =; if;
            va @; 1 get; 16 <; if;
                .f to-logfile !;
            then;
        then;

        "exceptions = []
strict = true
stale = \"reject\"
unsafe-vrps = \"accept\"
unknown-objects = \"warn\"
allow-dubious-hosts = false
disable-rsync = false
rsync-command = \"rsync\"
rsync-timeout = 300
disable-rrdp = false
rrdp-fallback = \"stale\"
rrdp-fallback-time = 3600
rrdp-max-delta-count = 100
rrdp-max-delta-list-len = 500
rrdp-timeout = 600
rrdp-read-timeout = 10
rrdp-tcp-keepalive = 60
rrdp-root-certs = []
rrdp-proxies = []
max-object-size = 20000000
max-ca-depth = 32
enable-bgpsec = true
dirty = false
validation-threads = 4
refresh = 600
retry = 600
expire = 7200
history-size = 10
rtr-tcp-keepalive = 60
rtr-client-metrics = false
log = \"file\"
log-file = \"log-file\"
log-level = \"warn\"
"

        enable-aspa @; if;
            "enable-aspa = true\n" ++;
        then;

        to-logfile @; if;
            "repository-log = \"file\"\nrepository-log-file = \"repository-log-file\"\nrepository-log-level = \"warn\"\n" ++;
        then;

        state-dir @; "/cache" ++;
        "repository-dir = \"{}\"" fmt;
        ++;
        1 mlist;
        state-dir @; "/config" ++; f>;

    then; then; then;

    cwd @; cd;
    ,,

: rpkiv.instances
    _rpkiv.gsd; gsd var; gsd !;
    gsd @; ls; is-dir grep; [gsd @; '' s] map;
    ,,

: rpkiv.type
    _rpkiv.gsd; swap; ++; /type ++; f<; shift; chomp;
    ,,

: rpkiv.clear
    _rpkiv.gsd; swap; ++; rmrf;
    ,,

: rpkiv.cd
    _rpkiv.gsd; swap; ++; cd;
    ,,

: _rpkiv.run.rpki-client
    cwd; cwd var; cwd !;
    _rpkiv.gsd; swap; ++; cd;
    tals ls; [-t{} fmt] map; ' ' join;

    "./rpki-validator {} -d ./cache -c ./output -j" fmtq; '"/g' '' s;
    cmd/c;
    r; dup; clone;
    [0 get; 1 =] grep; [1 get] map; last-stdout f>;
    [0 get; 2 =] grep; [1 get] map; last-stderr f>;

    output/json f<; from-json;
    dup; dup; aspas exists; if;
        aspas get;
        [providers [. join] providers hr] map;
        [(customer_asid providers) get; , join; \n ++] map;
        output/aspas f>;
    else;
        drop;
    then;
    roas get;
    [(asn prefix maxLength ta expires) get; , join; \n ++] map;
    output/roas f>;

    cwd @; cd;
    ,,

: _rpkiv.run.routinator
    cwd; cwd var; cwd !;
    _rpkiv.gsd; swap; ++; cd;

    log-file rmf;
    repository-log-file rmf;

    "./rpki-validator -v -v -v --no-rir-tals --extra-tals-dir ./tals -c ./config vrps -o output/json -f json"
    cmd/c;
    r; dup; clone;
    [0 get; 1 =] grep; [1 get] map; last-stdout f>;
    [0 get; 2 =] grep; [1 get] map;
        log-file is-file; if;
            log-file f<;
        else;
            ()
        then;
        repository-log-file is-file; if;
            repository-log-file f<;
        else;
            ()
        then;
        3 mlist;
        flatten;
        last-stderr f>;

    output/json f<; from-json;
    dup; dup; aspas exists; if;
        aspas get;
        [providers [[AS '' s] map; . join] providers hr] map;
        [(customer providers) get; , join; ^AS '' s; \n ++] map;
        output/aspas f>;
    else;
        drop;
    then;
    roas get;
    [(asn prefix maxLength ta) get; , join; ^AS '' s; \n ++] map;
    output/roas f>;

    cwd @; cd;
    ,,

: _rpkiv.run.fort
    cwd; cwd var; cwd !;
    _rpkiv.gsd; swap; ++; cd;

    .f has-aspa var!;
    ./version f<; shift; . split; va var!;
    va @; 0 get; 1 >=; if;
        va @; 1 get; 7 >=; if;
            .t has-aspa !;
        then;
    then;
    "" extra var!;
    has-aspa @; if;
        "--output.aspa=output/aspas" extra !;
    then;

    extra @; "./rpki-validator --tal=./tals --local-repository=./cache --mode=standalone --daemon=false --validation-log.enabled=true --validation-log.output=console --output.roa=output/roas {} --output.format=csv" fmt;
    cmd/c;
    r; dup; clone;
    [0 get; 1 =] grep; [1 get] map; last-stdout f>;
    [0 get; 2 =] grep; [1 get] map; last-stderr f>;

    output/roas f<;
    dup; shift; drop;
    [^AS '' s] map;
    output/roas2 f>;
    output/roas2 output/roas mv;

    output/aspas is-file; if;
        output/aspas f<; from-json; aspa get; each;
        [shift-all; . join; , swap; ++; ++; \n ++] map;
        output/aspas2 f>;
        output/aspas2 output/aspas mv;
    then;

    cwd @; cd;
    ,,

: rpkiv.run
    name var; name !;
    cwd; cwd var; cwd !;
    _rpkiv.gsd; name @; ++; /type ++; f<; shift; chomp;
    dup; rpki-client =; if;
        drop;
        cwd @; cd;
        name @; _rpkiv.run.rpki-client;
    else; dup; routinator =; if;
        drop;
        cwd @; cd;
        name @; _rpkiv.run.routinator;
    else; fort =; if;
        cwd @; cd;
        name @; _rpkiv.run.fort;
    else;
        "invalid RPKI validator type" error;
    then; then; then;
    ,,

: rpkiv.last-stdout
    _rpkiv.gsd; swap; ++; /last-stdout ++; f<;
    ,,

: rpkiv.last-stderr
    _rpkiv.gsd; swap; ++; /last-stderr ++; f<;
    ,,

: rpkiv.vrps-raw
    _rpkiv.gsd; swap; ++; /output/roas ++; f<;
    [chomp; , split] map;
    ,,

: _rpkiv.vrps.common
    [dup; 0 get; AS '' s;    0 swap; set;
     dup; 1 get; ip;         1 swap; set] map;
    ,,

: _rpkiv.vrps.rpki-client
    _rpkiv.vrps.common;
    [dup; 4 get; from-epoch; 4 swap; set;] map;
    ,,

: rpkiv.vrps
    name var; name !;
    name @; rpkiv.type; rpki-client =; if;
        name @; rpkiv.vrps-raw;
        _rpkiv.vrps.rpki-client;
    else;
        name @; rpkiv.vrps-raw;
        _rpkiv.vrps.common;
    then;
    ,,

: _rpkiv.aspas-raw
    _rpkiv.gsd; swap; ++; /output/aspas ++;
    dup; is-file; not; if;
        "RPKI validator does not support ASPAs" error;
    then;
    f<; [chomp; , split; 1 [. split] 1 lr] map;
    ,,

: rpkiv.aspas
    _rpkiv.aspas-raw
    ,,

: _rpkiv.aspas-hash
    _rpkiv.aspas-raw;
    h() ah var!;
    [ah @; swap; shift-all; set; drop] for;
    ah @; keys;
    [k var!; ah @; k @; get;
     s() swap; push for;
     ah @; k @; rot; set; drop] for;
    ah @;
    ,,

: rpkiv.rov
    rpkiv.vrps;
    _rpkiv.rov;
    ,,

: _rpkiv.rov
    vrps var!;
    asn var!;
    pfx var; ips; pfx !;
    pfx @; 0 get; ip.len; pfl var; pfl !;

    vrps @;
    [1 get; ips; dup; pfx @; union; =] grep; r;
    dup; len; 0 =; if;
        drop;
        unknown
    else;
        [0 get; asn @; =] grep;
        [2 get; pfl @; >=] grep;
        [1 get; ip.len; pfl @; <=] grep;
        count; 0 >; if;
            valid
        else;
            invalid
        then;
    then;
    ,,

: _rpkiv.aspa-hop-check
    s var!; f var!; ah var!;
    ah @; f @; exists; not; if;
        no-attestation
    else;
        ah @; f @; get;
        s @; exists; if;
            provider
        else;
            not-provider
        then;
    then;
    ,,

: _rpkiv.aspa-upstream
    min-down-ramp var!;
    max-down-ramp var!;
    min-up-ramp var!;
    max-up-ramp var!;
    as-path var!;

    as-path @; r; clone; len; apl var!;

    apl @; 0 =; if;
        invalid
    else; max-up-ramp @; apl @; <; if;
        invalid
    else; min-up-ramp @; apl @; <; if;
        unknown
    else;
        valid
    then; then; then;
    ,,

: _rpkiv.aspa-downstream
    min-down-ramp var!;
    max-down-ramp var!;
    min-up-ramp var!;
    max-up-ramp var!;
    as-path var!;

    as-path @; r; clone; len; apl var!;

    apl @; 0 =; if;
        invalid
    else; max-up-ramp @; max-down-ramp @; +; apl @; <; if;
        invalid
    else; min-up-ramp @; min-down-ramp @; +; apl @; <; if;
        unknown
    else;
        valid
    then; then; then;
    ,,

: rpkiv.av
    _rpkiv.aspas-hash;
    _rpkiv.av;
    ,,

: _rpkiv.av
    ah var!;
    as-path var!;

    0 last-asn var!;
    as-path @; reverse;
    [dup; last-asn @; =; if;
        drop;
        ()
     else;
        dup; last-asn !;
        1 mlist;
     then] map;
    flatten; r;
    final-as-path var!;

    final-as-path @; r; clone; len; apl var!;

    null max-up-ramp var!;
    0 index var!;
    begin;
        ah @;
        final-as-path @; index @; get;
        final-as-path @; index @; 1 +; get;
        _rpkiv.aspa-hop-check;
        not-provider =; if;
            index @; 1 +; max-up-ramp !;
            leave;
        then;
        index @; 1 +; index !;
        index @; apl @; 1 -; <; not; until;
    max-up-ramp @; is-null; if;
        apl @; max-up-ramp !;
    then;

    null min-up-ramp var!;
    0 index var!;
    begin;
        ah @;
        final-as-path @; index @; get;
        final-as-path @; index @; 1 +; get;
        _rpkiv.aspa-hop-check;
        provider =; not; if;
            index @; 1 +; min-up-ramp !;
            leave;
        then;
        index @; 1 +; index !;
        index @; apl @; 1 -; <; not; until;
    min-up-ramp @; is-null; if;
        apl @; min-up-ramp !;
    then;

    null max-down-ramp var!;
    apl @; 1 -; index var!;
    begin;
        ah @;
        final-as-path @; index @; get;
        final-as-path @; index @; 1 -; get;
        _rpkiv.aspa-hop-check;
        not-provider =; if;
            apl @; index @; 1 +; -; 1 +; max-down-ramp !;
            leave;
        then;
        index @; 1 -; index !;
        index @; 0 >; not; until;
    max-down-ramp @; is-null; if;
        apl @; max-down-ramp !;
    then;

    null min-down-ramp var!;
    apl @; 1 -; index var!;
    begin;
        ah @;
        final-as-path @; index @; get;
        final-as-path @; index @; 1 -; get;
        _rpkiv.aspa-hop-check;
        provider =; not; if;
            apl @; index @; 1 +; -; 1 +; min-down-ramp !;
            leave;
        then;
        index @; 1 -; index !;
        index @; 0 >; not; until;
    min-down-ramp @; is-null; if;
        apl @; min-down-ramp !;
    then;

    as-path @;
    max-up-ramp @;
    min-up-ramp @;
    max-down-ramp @;
    min-down-ramp @;

    ah @; as-path @; 0 get; get;
    dup; is-null; if;
        drop;
        _rpkiv.aspa-downstream;
    else; as-path @; 1 get; exists; not; if;
        _rpkiv.aspa-upstream;
    else;
        _rpkiv.aspa-downstream;
    then; then;
    ,,

: rpkiv.file-raw
    cwd; cwd var; cwd !;
    name var; name !;
    _rpkiv.gsd; name @; ++; cd;
    type f<; shift; chomp; rpki-client =; not; if;
        "rpkiv.file-raw only available for rpki-client" error;
    then;
    tals ls; [-t{} fmt] map; ' ' join;
    {./rpki-validator {} -d ./cache -f {} -j}/o;
    from-json;
    ,,

: _rpkiv.file-annotate
    dup; valid_since exists; if;
        dup; valid_since get; from-epoch; valid_since swap; set;
    then;
    dup; valid_until exists; if;
        dup; valid_until get; from-epoch; valid_until swap; set;
    then;
    dup; expires exists; if;
        dup; expires get; from-epoch; expires swap; set;
    then;
    dup; signing_time exists; if;
        dup; signing_time get; from-epoch; signing_time swap; set;
    then;
    dup; vrps exists; if;
        dup; vrps get;
             [dup; prefix get; ip; prefix swap; set] map;
        vrps swap; set;
    then;
    dup; subordinate_resources exists; if;
        asres var;
        ipres var;
        dup; subordinate_resources get;
        dup; clone; [ip_prefix exists] grep;
                    [ip_prefix get] map; ips; ipres !;
        dup; clone; [ip_range exists]  grep;
                    [ip_range get; (min max) get; shift-all; - swap; ++; ++] map;
                    ips;
             ipres @; union; ipres !;
        dup; clone; [asid exists] grep;
                    [asid get] map; r; asres !;
             clone; [asrange exists] grep;
                    [asrange get; (min max) get] map; r;
             asres @; swap; ++; asres !;
        h() asns asres @; r; set;
            ips  ipres @; r; set;
        subordinate_resources swap; set;
    then;
    dup; revoked_certs exists; if;
        dup; revoked_certs get;
             [dup; date get; "%a %d %b %Y %T %z" strptime; date swap; set] map;
        revoked_certs swap; set;
    then;
    ,,

:~ rpkiv.files 2 2
    drop;
    cwd; cwd var; cwd !;
    name var; name !;
    files var; files !;
    _rpkiv.gsd; name @; ++; rsv var; rsv !;
    rsv @; cd;
    type f<; shift; chomp; rpki-client =; not; if;
        "rpkiv.files only available for rpki-client" error;
    then;
    tals ls; [-t{} fmt] map; ' ' join; talstr var; talstr !;
    begin;
        files @; 100 take; r;
        dup; len; 0 =; if;
            drop;
            leave;
        else;
            dup; len; range; [drop; "-f {}"] map; ' ' joinr;
            talstr @;
            rsv @; cd;
            "./rpki-validator {} -d ./cache {} -j" fmt; cmdstr var; cmdstr !;
            shift-all; cmdstr @; fmt;
            cmd; res var; res !;
            cwd @; cd;
            begin;
                res @;
                ["^}\n" m] before; r;
                dup; len; 0 =; if;
                    drop;
                    leave;
                else;
                    "}\n" push; '' join;
                    from-json;
                    _rpkiv.file-annotate;
                    yield;
                then;
                0 until;
        then;
        0 until;
    cwd @; cd;
    ,,

: rpkiv.file
    swap; 1 mlist; swap; rpkiv.files;
    ,,
