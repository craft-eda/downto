-- Whole legal programs, each analysed at once: every chosen overload,
-- conversion and deferral is a row.

-- CASE: e1 literal overloading, access values, records, numeric_std, fixed_pkg, float_pkg, math_real and textio
-- TOOLS: accept
-- ROW: 0 @1 => std.standard.integer (from universal_integer)
-- ROW: 1 @1 => std.standard.integer (from universal_integer)
-- ROW: 0 @2 => std.standard.integer (from universal_integer)
-- ROW: 1 @2 => std.standard.integer (from universal_integer)
-- ROW: 1 @3 => std.standard.integer (from universal_integer)
-- ROW: 3 @1 => std.standard.integer (from universal_integer)
-- ROW: 3 @2 => std.standard.integer (from universal_integer)
-- ROW: 0 @3 => std.standard.integer (from universal_integer)
-- ROW: std_logic_vector(to_unsigned(n, 8)) => ieee.std_logic_1164.std_ulogic_vector conversion
-- ROW: to_unsigned(n, 8) => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std.to_unsigned[1]
-- ROW: 8 @1 => std.standard.integer (from universal_integer)
-- ROW: 1 @4 => std.standard.integer (from universal_integer)
-- ROW: 2 @1 => std.standard.integer (from universal_integer)
-- ROW: integer'image(x) => std.standard.string attribute image
-- ROW: 7 @1 => std.standard.integer (from universal_integer)
-- ROW: 0 @4 => std.standard.integer (from universal_integer)
-- ROW: 0 @5 => std.standard.integer (from universal_integer)
-- ROW: 1 @5 => std.standard.integer (from universal_integer)
-- ROW: 3 @3 => std.standard.integer (from universal_integer)
-- ROW: -4 @1 => std.standard.integer via implicit "-" [std.standard.integer] of std.standard.integer
-- ROW: 4 @1 => std.standard.integer (from universal_integer)
-- ROW: 3 @4 => std.standard.integer (from universal_integer)
-- ROW: -4 @2 => std.standard.integer via implicit "-" [std.standard.integer] of std.standard.integer
-- ROW: 4 @2 => std.standard.integer (from universal_integer)
-- ROW: (1, 2) => work.e1(t).mat subaggregate
-- ROW: 1 @6 => std.standard.integer (from universal_integer)
-- ROW: 2 @2 => std.standard.integer (from universal_integer)
-- ROW: (3, 4) => work.e1(t).mat subaggregate
-- ROW: 3 @5 => std.standard.integer (from universal_integer)
-- ROW: 4 @3 => std.standard.integer (from universal_integer)
-- ROW: 7 @2 => std.standard.integer (from universal_integer)
-- ROW: 0 @6 => std.standard.integer (from universal_integer)
-- ROW: 0 @7 => std.standard.integer (from universal_integer)
-- ROW: 1 @7 => std.standard.integer (from universal_integer)
-- ROW: 3 @6 => std.standard.integer (from universal_integer)
-- ROW: 0 @8 => std.standard.integer (from universal_integer)
-- ROW: 1 @8 => std.standard.integer (from universal_integer)
-- ROW: 3 @7 => std.standard.integer (from universal_integer)
-- ROW: sel(color'(red)) + sel(light'(green)) => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: sel(color'(red)) => std.standard.integer via work.e1(t).sel[1]
-- ROW: color'(red) => work.e1(t).color qualified
-- ROW: red @1 => work.e1(t).color via work.e1(t).red[1]
-- ROW: sel(light'(green)) => std.standard.integer via work.e1(t).sel[2]
-- ROW: light'(green) => work.e1(t).light qualified
-- ROW: green @1 => work.e1(t).light via work.e1(t).green[2]
-- ROW: red @2 => work.e1(t).color via work.e1(t).red[1]
-- ROW: red @3 => work.e1(t).light via work.e1(t).red[2]
-- ROW: c = red => std.standard.boolean via implicit "=" [work.e1(t).color, work.e1(t).color] of work.e1(t).color
-- ROW: red @4 => work.e1(t).color via work.e1(t).red[1]
-- ROW: lt = green => std.standard.boolean via implicit "=" [work.e1(t).light, work.e1(t).light] of work.e1(t).light
-- ROW: green @2 => work.e1(t).light via work.e1(t).green[2]
-- ROW: red < blue => std.standard.boolean via implicit "<" [work.e1(t).color, work.e1(t).color] of work.e1(t).color
-- ROW: red @5 => work.e1(t).color via work.e1(t).red[1]
-- ROW: blue @1 => work.e1(t).color via work.e1(t).blue
-- ROW: color'pos(green) => std.standard.integer (from universal_integer) attribute pos
-- ROW: green @3 => work.e1(t).color via work.e1(t).green[1]
-- ROW: 'X' @1 => std.standard.character via std.standard.'X'
-- ROW: bv(0) => work.e1(t).bits4 index
-- ROW: 0 @9 => std.standard.integer (from universal_integer)
-- ROW: 'X' @2 => work.e1(t).bits4 via work.e1(t).'X'
-- ROW: bv(1) = 'Z' => std.standard.boolean via implicit "=" [work.e1(t).bits4, work.e1(t).bits4] of work.e1(t).bits4
-- ROW: bv(1) => work.e1(t).bits4 index
-- ROW: 1 @9 => std.standard.integer (from universal_integer)
-- ROW: 'Z' => work.e1(t).bits4 via work.e1(t).'Z'
-- ROW: m(1, 0) => std.standard.integer index
-- ROW: 1 @10 => std.standard.integer (from universal_integer)
-- ROW: 0 @10 => std.standard.integer (from universal_integer)
-- ROW: p.val @1 => std.standard.integer element val
-- ROW: 3 @8 => std.standard.integer (from universal_integer)
-- ROW: p.all.val => std.standard.integer element val
-- ROW: p.all @1 => work.e1(t).node dereference
-- ROW: p.val + 1 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: p.val @2 => std.standard.integer element val
-- ROW: 1 @11 => std.standard.integer (from universal_integer)
-- ROW: p.next_n => work.e1(t).node_ptr element next_n
-- ROW: p.all.next_n.val => std.standard.integer element val
-- ROW: p.all.next_n => work.e1(t).node_ptr element next_n
-- ROW: p.all @2 => work.e1(t).node dereference
-- ROW: p.tag @1 => std.standard.string element tag
-- ROW: p.tag(1) => std.standard.character index
-- ROW: p.tag @2 => std.standard.string element tag
-- ROW: 1 @12 => std.standard.integer (from universal_integer)
-- ROW: get.a & get.a => ieee.numeric_std.unresolved_unsigned via implicit "&" [ieee.numeric_std.unresolved_unsigned, ieee.numeric_std.unresolved_unsigned] of ieee.numeric_std.unresolved_unsigned
-- ROW: get.a @1 => ieee.numeric_std.unresolved_unsigned element a
-- ROW: get @1 => work.e1(t).rec2 via work.e1(t).get
-- ROW: get.a @2 => ieee.numeric_std.unresolved_unsigned element a
-- ROW: get @2 => work.e1(t).rec2 via work.e1(t).get
-- ROW: get.b => work.e1(t).color element b
-- ROW: get @3 => work.e1(t).rec2 via work.e1(t).get
-- ROW: vec(3)(3 downto 0) => ieee.std_logic_1164.std_ulogic_vector slice
-- ROW: vec(3) @1 => ieee.std_logic_1164.std_ulogic_vector via work.e1(t).vec
-- ROW: 3 @9 => std.standard.integer (from universal_integer)
-- ROW: 3 @10 => std.standard.integer (from universal_integer)
-- ROW: 0 @11 => std.standard.integer (from universal_integer)
-- ROW: vec(3)(7 downto 4) => ieee.std_logic_1164.std_ulogic_vector slice
-- ROW: vec(3) @2 => ieee.std_logic_1164.std_ulogic_vector via work.e1(t).vec
-- ROW: 3 @11 => std.standard.integer (from universal_integer)
-- ROW: 7 @3 => std.standard.integer (from universal_integer)
-- ROW: 4 @4 => std.standard.integer (from universal_integer)
-- ROW: sv(0) => ieee.std_logic_1164.std_ulogic index
-- ROW: 0 @12 => std.standard.integer (from universal_integer)
-- ROW: vec(3)(0) => ieee.std_logic_1164.std_ulogic index
-- ROW: vec(3) @3 => ieee.std_logic_1164.std_ulogic_vector via work.e1(t).vec
-- ROW: 3 @12 => std.standard.integer (from universal_integer)
-- ROW: 0 @13 => std.standard.integer (from universal_integer)
-- ROW: name_of(100) => std.standard.string via work.e1(t).name_of
-- ROW: 100 => std.standard.integer (from universal_integer)
-- ROW: rr(0).a => ieee.numeric_std.unresolved_unsigned element a
-- ROW: rr(0) => work.e1(t).rec2 index
-- ROW: 0 @14 => std.standard.integer (from universal_integer)
-- ROW: rr(1).b => work.e1(t).color element b
-- ROW: rr(1) => work.e1(t).rec2 index
-- ROW: 1 @13 => std.standard.integer (from universal_integer)
-- ROW: blue @2 => work.e1(t).color via work.e1(t).blue
-- ROW: my_resize(u, 8) => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std.resize[2]
-- ROW: 8 @2 => std.standard.integer (from universal_integer)
-- ROW: sll_alias(u, 1) => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std."sll"[1]
-- ROW: 1 @14 => std.standard.integer (from universal_integer)
-- ROW: resize(u(3 downto 0), 8) => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std.resize[2]
-- ROW: u(3 downto 0) => ieee.numeric_std.unresolved_unsigned slice
-- ROW: 3 @13 => std.standard.integer (from universal_integer)
-- ROW: 0 @15 => std.standard.integer (from universal_integer)
-- ROW: 8 @3 => std.standard.integer (from universal_integer)
-- ROW: u srl 1 => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std."srl"[1]
-- ROW: 1 @15 => std.standard.integer (from universal_integer)
-- ROW: show(1) => procedure via work.e1(t).show[1]
-- ROW: 1 @16 => std.standard.integer (from universal_integer)
-- ROW: show("abc") => procedure via work.e1(t).show[2]
-- ROW: show(i) => procedure via work.e1(t).show[1]
-- ROW: to_sfixed(1.5, sf) => ieee.fixed_pkg.unresolved_sfixed via ieee.fixed_pkg.to_sfixed[4]
-- ROW: 1.5 @1 => std.standard.real (from universal_real)
-- ROW: to_sfixed(1.5, 3, -4) => ieee.fixed_pkg.unresolved_sfixed via ieee.fixed_pkg.to_sfixed[3]
-- ROW: 1.5 @2 => std.standard.real (from universal_real)
-- ROW: 3 @14 => std.standard.integer (from universal_integer)
-- ROW: -4 @3 => std.standard.integer via implicit "-" [std.standard.integer] of std.standard.integer
-- ROW: 4 @5 => std.standard.integer (from universal_integer)
-- ROW: to_ufixed(2, uf) => ieee.fixed_pkg.unresolved_ufixed via ieee.fixed_pkg.to_ufixed[2]
-- ROW: 2 @3 => std.standard.integer (from universal_integer)
-- ROW: resize(sf + sf, sf) => ieee.fixed_pkg.unresolved_sfixed via ieee.fixed_pkg.resize[4]
-- ROW: sf + sf => ieee.fixed_pkg.unresolved_sfixed via ieee.fixed_pkg."+"[2]
-- ROW: resize(uf * uf, uf'high, uf'low) => ieee.fixed_pkg.unresolved_ufixed via ieee.fixed_pkg.resize[1]
-- ROW: uf * uf => ieee.fixed_pkg.unresolved_ufixed via ieee.fixed_pkg."*"[1]
-- ROW: uf'high => std.standard.integer attribute high
-- ROW: uf'low => std.standard.integer attribute low
-- ROW: to_real(sf) => std.standard.real via ieee.fixed_pkg.to_real[2]
-- ROW: to_float(1.5, fl) => ieee.float_pkg.unresolved_float via ieee.float_pkg.to_float[9]
-- ROW: 1.5 @3 => std.standard.real (from universal_real)
-- ROW: fl + fl => ieee.float_pkg.unresolved_float via ieee.float_pkg."+"[1]
-- ROW: to_real(fl) => std.standard.real via ieee.float_pkg.to_real
-- ROW: sqrt(2.0) + sin(MATH_PI) + log2(8.0) + ceil(1.5) + floor(r) + realmax(1.0, r) => std.standard.real via implicit "+" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: sqrt(2.0) + sin(MATH_PI) + log2(8.0) + ceil(1.5) + floor(r) => std.standard.real via implicit "+" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: sqrt(2.0) + sin(MATH_PI) + log2(8.0) + ceil(1.5) => std.standard.real via implicit "+" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: sqrt(2.0) + sin(MATH_PI) + log2(8.0) => std.standard.real via implicit "+" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: sqrt(2.0) + sin(MATH_PI) => std.standard.real via implicit "+" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: sqrt(2.0) => std.standard.real via ieee.math_real.sqrt
-- ROW: 2.0 => std.standard.real (from universal_real)
-- ROW: sin(MATH_PI) => std.standard.real via ieee.math_real.sin
-- ROW: log2(8.0) => std.standard.real via ieee.math_real.log2
-- ROW: 8.0 => std.standard.real (from universal_real)
-- ROW: ceil(1.5) => std.standard.real via ieee.math_real.ceil
-- ROW: 1.5 @4 => std.standard.real (from universal_real)
-- ROW: floor(r) => std.standard.real via ieee.math_real.floor
-- ROW: realmax(1.0, r) => std.standard.real via ieee.math_real.realmax
-- ROW: 1.0 => std.standard.real (from universal_real)
-- ROW: integer(ceil(log2(real(256)))) => std.standard.integer conversion
-- ROW: ceil(log2(real(256))) => std.standard.real via ieee.math_real.ceil
-- ROW: log2(real(256)) => std.standard.real via ieee.math_real.log2
-- ROW: real(256) => std.standard.real conversion
-- ROW: write(l, string'("hello")) => procedure via std.textio.write[8]
-- ROW: string'("hello") => std.standard.string qualified
-- ROW: write(l, i) => procedure via std.textio.write[5]
-- ROW: write(l, r, right, 10, 3) => procedure via std.textio.write[6]
-- ROW: right => std.textio.side via std.textio.right
-- ROW: 10 => std.standard.integer (from universal_integer)
-- ROW: 3 @15 => std.standard.integer (from universal_integer)
-- ROW: write(l, now) => procedure via std.textio.write[9]
-- ROW: now => std.standard.time via std.standard.now
-- ROW: write(l, 5 ns) => procedure via std.textio.write[9]
-- ROW: write(l, true) => procedure via std.textio.write[3]
-- ROW: true => std.standard.boolean via std.standard.true
-- ROW: write(l, 'c') => procedure via std.textio.write[4]
-- ROW: 'c' => std.standard.character via std.standard.'c'
-- ROW: write(l, std_logic_vector'("01")) => procedure via ieee.std_logic_1164.write[2]
-- ROW: std_logic_vector'("01") => ieee.std_logic_1164.std_ulogic_vector qualified
-- ROW: write(l, to_string(u)) => procedure via std.textio.write[8]
-- ROW: to_string(u) => std.standard.string via implicit to_string [ieee.numeric_std.unresolved_unsigned] of ieee.numeric_std.unresolved_unsigned
-- ROW: write(l, to_hstring(u)) => procedure via std.textio.write[8]
-- ROW: to_hstring(u) => std.standard.string via ieee.numeric_std.to_hstring[1]
-- ROW: writeline(output, l) => procedure via std.textio.writeline
-- ROW: hwrite(l, s1) => procedure via ieee.std_logic_1164.hwrite
-- ROW: swrite(l, "abc") => procedure via std.textio.write[8]
-- ROW: read(l, i) => procedure via std.textio.read[10]
-- ROW: deallocate(l) => procedure via implicit deallocate [std.textio.line] of std.textio.line
-- ROW: to_string(sv) & to_hstring(s1) => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: to_string(sv) => std.standard.string via implicit to_string [ieee.std_logic_1164.std_ulogic_vector] of ieee.std_logic_1164.std_ulogic_vector
-- ROW: to_hstring(s1) => std.standard.string via ieee.std_logic_1164.to_hstring
-- ROW: note => std.standard.severity_level via std.standard.note
-- ROW: s1 = x"00" => std.standard.boolean via implicit "=" [ieee.std_logic_1164.std_ulogic_vector, ieee.std_logic_1164.std_ulogic_vector] of ieee.std_logic_1164.std_ulogic_vector
-- ROW: rising_edge(clk) => std.standard.boolean via ieee.std_logic_1164.rising_edge
-- ROW: clk'event and clk = '1' => std.standard.boolean via implicit "and" [std.standard.boolean, std.standard.boolean] of std.standard.boolean
-- ROW: clk'event => std.standard.boolean attribute event
-- ROW: clk = '1' @1 => std.standard.boolean via implicit "=" [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic] of ieee.std_logic_1164.std_ulogic
-- ROW: '1' @1 => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'1'
-- ROW: s1'stable => std.standard.boolean attribute stable
-- ROW: s1'stable(1 ns) => std.standard.boolean attribute stable
-- ROW: s1'length + s1'high - s1'low + s1'left + s1'right => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: s1'length + s1'high - s1'low + s1'left => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: s1'length + s1'high - s1'low => std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: s1'length + s1'high => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: s1'length => std.standard.integer (from universal_integer) attribute length
-- ROW: s1'high => std.standard.integer attribute high
-- ROW: s1'low => std.standard.integer attribute low
-- ROW: s1'left => std.standard.integer attribute left
-- ROW: s1'right => std.standard.integer attribute right
-- ROW: s1'range => std.standard.integer attribute range
-- ROW: s1'reverse_range => std.standard.integer attribute reverse_range
-- ROW: 0 @16 => std.standard.integer (from universal_integer)
-- ROW: 3 @16 => std.standard.integer (from universal_integer)
-- ROW: integer'value("3") => std.standard.integer attribute value
-- ROW: color'image(red)(1 to 3) => std.standard.string slice
-- ROW: color'image(red) => std.standard.string attribute image
-- ROW: red @6 => work.e1(t).color via work.e1(t).red[1]
-- ROW: 1 @17 => std.standard.integer (from universal_integer)
-- ROW: 3 @17 => std.standard.integer (from universal_integer)
-- ROW: color'val(1) => work.e1(t).color attribute val
-- ROW: color'succ(red) => work.e1(t).color attribute succ
-- ROW: red @7 => work.e1(t).color via work.e1(t).red[1]
-- ROW: color'high => work.e1(t).color attribute high
-- ROW: natural'high => std.standard.integer attribute high
-- ROW: real'high => std.standard.real attribute high
-- ROW: clk = '1' @2 => std.standard.boolean via implicit "=" [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic] of ieee.std_logic_1164.std_ulogic
-- ROW: '1' @2 => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'1'
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.fixed_pkg.all;
use ieee.float_pkg.all;
use ieee.math_real.all;
use std.textio.all;
entity e1 is end;
architecture t of e1 is
  type color is (red, green, blue);
  type light is (red, amber, green);
  type bits4 is ('0', '1', 'X', 'Z');
  type bits4_vec is array (natural range <>) of bits4;
  type mat is array (0 to 1, 0 to 1) of integer;
  type node;
  type node_ptr is access node;
  type node is record
    val : integer;
    next_n : node_ptr;
    tag : string(1 to 3);
  end record;
  type rec2 is record a : unsigned(3 downto 0); b : color; end record;
  type rec2_arr is array (natural range <>) of rec2;
  function get return rec2 is variable r : rec2; begin return r; end;
  function vec(n : natural) return std_logic_vector is begin return std_logic_vector(to_unsigned(n, 8)); end;
  function sel(c : color) return integer is begin return 1; end;
  function sel(l : light) return integer is begin return 2; end;
  function name_of(x : integer) return string is begin return integer'image(x); end;
  alias my_resize is resize [unsigned, natural return unsigned];
  alias sll_alias is "sll" [unsigned, integer return unsigned];
  procedure show(x : integer) is begin end;
  procedure show(x : string) is begin end;
  signal s1 : std_logic_vector(7 downto 0);
  signal bv : bits4_vec(0 to 1) := "0X";
  signal sf : sfixed(3 downto -4);
  signal uf : ufixed(3 downto -4);
  signal fl : float32;
  signal clk : std_logic;
  constant m : mat := ((1, 2), (3, 4));
begin
  process
    variable l : line;
    variable i : integer;
    variable r : real;
    variable p : node_ptr;
    variable u : unsigned(7 downto 0);
    variable c : color;
    variable lt : light;
    variable ch : character;
    variable rr : rec2_arr(0 to 1);
    variable b : boolean;
    variable sv : std_logic_vector(3 downto 0);
    variable st : string(1 to 3);
  begin
    i := sel(color'(red)) + sel(light'(green));
    c := red; lt := red;
    b := c = red;
    b := lt = green;
    b := red < blue;
    i := color'pos(green);
    ch := 'X';
    bv(0) <= 'X';
    b := bv(1) = 'Z';
    i := m(1, 0);
    p := new node;
    p.val := 3;
    p.all.val := p.val + 1;
    p.next_n := null;
    i := p.all.next_n.val;
    st := p.tag;
    ch := p.tag(1);
    u := get.a & get.a;
    c := get.b;
    sv := vec(3)(3 downto 0);
    sv := vec(3)(7 downto 4);
    sv(0) := vec(3)(0);
    st := name_of(100);
    rr(0).a := "0000";
    rr(1).b := blue;
    u := my_resize(u, 8);
    u := sll_alias(u, 1);
    u := resize(u(3 downto 0), 8);
    u := u srl 1;
    show(1);
    show("abc");
    show(i);
    sf <= to_sfixed(1.5, sf);
    sf <= to_sfixed(1.5, 3, -4);
    uf <= to_ufixed(2, uf);
    sf <= resize(sf + sf, sf);
    uf <= resize(uf * uf, uf'high, uf'low);
    r := to_real(sf);
    fl <= to_float(1.5, fl);
    fl <= fl + fl;
    r := to_real(fl);
    r := sqrt(2.0) + sin(MATH_PI) + log2(8.0) + ceil(1.5) + floor(r) + realmax(1.0, r);
    i := integer(ceil(log2(real(256))));
    write(l, string'("hello"));
    write(l, i);
    write(l, r, right, 10, 3);
    write(l, now);
    write(l, 5 ns);
    write(l, true);
    write(l, 'c');
    write(l, std_logic_vector'("01"));
    write(l, to_string(u));
    write(l, to_hstring(u));
    writeline(output, l);
    hwrite(l, s1);
    swrite(l, "abc");
    read(l, i);
    deallocate(l);
    report to_string(sv) & to_hstring(s1) severity note;
    assert s1 = x"00" report "x";
    b := rising_edge(clk);
    b := clk'event and clk = '1';
    b := s1'stable;
    b := s1'stable(1 ns);
    i := s1'length + s1'high - s1'low + s1'left + s1'right;
    for k in s1'range loop i := k; end loop;
    for k in s1'reverse_range loop i := k; end loop;
    for k in 0 to 3 loop i := k; end loop;
    for k in color loop c := k; end loop;
    i := integer'value("3");
    st := color'image(red)(1 to 3);
    c := color'val(1);
    c := color'succ(red);
    c := color'high;
    i := natural'high;
    r := real'high;
    wait for 10 ns;
    wait until clk = '1';
    wait on clk;
    wait;
  end process;
end;

-- CASE: e2 overloads told apart by result type, defaults, conditions and case statements
-- TOOLS: accept
-- ROW: true => std.standard.boolean via std.standard.true
-- ROW: '1' @1 => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'1'
-- ROW: '1' @2 => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'1'
-- ROW: 0 @1 => std.standard.integer (from universal_integer)
-- ROW: 3 @1 => std.standard.integer (from universal_integer)
-- ROW: 0 @2 => std.standard.integer (from universal_integer)
-- ROW: 1 @1 => std.standard.integer (from universal_integer)
-- ROW: 2 @1 => std.standard.integer (from universal_integer)
-- ROW: a + b => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 3 @2 => std.standard.integer (from universal_integer)
-- ROW: 0 @3 => std.standard.integer (from universal_integer)
-- ROW: 3 @3 => std.standard.integer (from universal_integer)
-- ROW: 0 @4 => std.standard.integer (from universal_integer)
-- ROW: a(0) @1 => ieee.std_logic_1164.std_ulogic index
-- ROW: 0 @5 => std.standard.integer (from universal_integer)
-- ROW: ?? g(1) @1 => condition via ieee.std_logic_1164."??"
-- ROW: g(1) @1 => ieee.std_logic_1164.std_ulogic via work.e2(t).g
-- ROW: 1 @2 => std.standard.integer (from universal_integer)
-- ROW: b(0) => ieee.std_logic_1164.std_ulogic index
-- ROW: 0 @6 => std.standard.integer (from universal_integer)
-- ROW: '1' @3 => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'1'
-- ROW: ?? sl and y => condition via ieee.std_logic_1164."??"
-- ROW: sl and y => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164."and"[1]
-- ROW: '0' @1 => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'0'
-- ROW: a = to_unsigned(5, 4) => std.standard.boolean via ieee.numeric_std."="[1]
-- ROW: to_unsigned(5, 4) @1 => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std.to_unsigned[1]
-- ROW: 5 @1 => std.standard.integer (from universal_integer)
-- ROW: 4 @1 => std.standard.integer (from universal_integer)
-- ROW: to_unsigned(5, 4) = 5 => std.standard.boolean via ieee.numeric_std."="[5]
-- ROW: to_unsigned(5, 4) @2 => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std.to_unsigned[1]
-- ROW: 5 @2 => std.standard.integer (from universal_integer)
-- ROW: 4 @2 => std.standard.integer (from universal_integer)
-- ROW: 5 @3 => std.standard.integer (from universal_integer)
-- ROW: "0000" = a => std.standard.boolean via ieee.numeric_std."="[1]
-- ROW: a = x"0" => std.standard.boolean via ieee.numeric_std."="[1]
-- ROW: a /= "0000" => std.standard.boolean via ieee.numeric_std."/="[1]
-- ROW: a(0) ?= '1' => ieee.std_logic_1164.std_ulogic via implicit "?=" [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic] of ieee.std_logic_1164.std_ulogic
-- ROW: a(0) @2 => ieee.std_logic_1164.std_ulogic index
-- ROW: 0 @7 => std.standard.integer (from universal_integer)
-- ROW: '1' @4 => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'1'
-- ROW: 7 @1 => std.standard.integer (from universal_integer)
-- ROW: 0 @8 => std.standard.integer (from universal_integer)
-- ROW: f(1) => std.standard.boolean via work.e2(t).f[1]
-- ROW: 1 @3 => std.standard.integer (from universal_integer)
-- ROW: ?? g(1) @2 => condition via ieee.std_logic_1164."??"
-- ROW: g(1) @2 => ieee.std_logic_1164.std_ulogic via work.e2(t).g
-- ROW: 1 @4 => std.standard.integer (from universal_integer)
-- ROW: sl = '1' and bb => std.standard.boolean via implicit "and" [std.standard.boolean, std.standard.boolean] of std.standard.boolean
-- ROW: sl = '1' => std.standard.boolean via implicit "=" [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic] of ieee.std_logic_1164.std_ulogic
-- ROW: '1' @5 => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'1'
-- ROW: ?? g(2) => condition via ieee.std_logic_1164."??"
-- ROW: g(2) => ieee.std_logic_1164.std_ulogic via work.e2(t).g
-- ROW: 2 @2 => std.standard.integer (from universal_integer)
-- ROW: k @1 => std.standard.integer via work.e2(t).k
-- ROW: k + 1 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: k @2 => std.standard.integer via work.e2(t).k
-- ROW: 1 @5 => std.standard.integer (from universal_integer)
-- ROW: k(b => 5) => std.standard.integer via work.e2(t).k
-- ROW: 5 @4 => std.standard.integer (from universal_integer)
-- ROW: k(3) => std.standard.integer via work.e2(t).k
-- ROW: 3 @4 => std.standard.integer (from universal_integer)
-- ROW: a & b => ieee.numeric_std.unresolved_unsigned via implicit "&" [ieee.numeric_std.unresolved_unsigned, ieee.numeric_std.unresolved_unsigned] of ieee.numeric_std.unresolved_unsigned
-- ROW: unsigned(s) & a => ieee.numeric_std.unresolved_unsigned via implicit "&" [ieee.numeric_std.unresolved_unsigned, ieee.numeric_std.unresolved_unsigned] of ieee.numeric_std.unresolved_unsigned
-- ROW: unsigned(s) => ieee.numeric_std.unresolved_unsigned conversion
-- ROW: "0000" & a => ieee.numeric_std.unresolved_unsigned via implicit "&" [ieee.numeric_std.unresolved_unsigned, ieee.numeric_std.unresolved_unsigned] of ieee.numeric_std.unresolved_unsigned
-- ROW: a & "0000" => ieee.numeric_std.unresolved_unsigned via implicit "&" [ieee.numeric_std.unresolved_unsigned, ieee.numeric_std.unresolved_unsigned] of ieee.numeric_std.unresolved_unsigned
-- ROW: x"0" & a => ieee.numeric_std.unresolved_unsigned via implicit "&" [ieee.numeric_std.unresolved_unsigned, ieee.numeric_std.unresolved_unsigned] of ieee.numeric_std.unresolved_unsigned
-- ROW: 1 @6 => std.standard.integer (from universal_integer)
-- ROW: 2 @3 => std.standard.integer (from universal_integer)
-- ROW: 3 @5 => std.standard.integer (from universal_integer)
-- ROW: 5 @5 => std.standard.integer (from universal_integer)
-- ROW: "a" & "b" => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: "v=" & integer'image(v) & LF & "x" => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: "v=" & integer'image(v) & LF => std.standard.string via implicit "&" [std.standard.string, std.standard.character] of std.standard.string
-- ROW: "v=" & integer'image(v) => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(v) => std.standard.string attribute image
-- ROW: LF => std.standard.character via std.standard.lf
-- ROW: a = b => std.standard.boolean via ieee.numeric_std."="[1]
-- ROW: to_integer(a) = 3 => std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: to_integer(a) @1 => std.standard.integer via ieee.numeric_std.to_integer[1]
-- ROW: 3 @6 => std.standard.integer (from universal_integer)
-- ROW: "n" & to_string(a) => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: to_string(a) => std.standard.string via implicit to_string [ieee.numeric_std.unresolved_unsigned] of ieee.numeric_std.unresolved_unsigned
-- ROW: to_integer(a) * 2 ** 2 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: to_integer(a) @2 => std.standard.integer via ieee.numeric_std.to_integer[1]
-- ROW: 2 ** 2 => std.standard.integer via implicit "**" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @4 => std.standard.integer (from universal_integer)
-- ROW: 2 @5 => std.standard.integer (from universal_integer)
-- ROW: 2 ** to_integer(a) => std.standard.integer via implicit "**" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @6 => std.standard.integer (from universal_integer)
-- ROW: to_integer(a) @3 => std.standard.integer via ieee.numeric_std.to_integer[1]
-- ROW: to_unsigned(2 ** 7, 8) => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std.to_unsigned[1]
-- ROW: 2 ** 7 => std.standard.integer via implicit "**" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @7 => std.standard.integer (from universal_integer)
-- ROW: 7 @2 => std.standard.integer (from universal_integer)
-- ROW: 8 @1 => std.standard.integer (from universal_integer)
-- ROW: u + to_integer(a) => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std."+"[7]
-- ROW: to_integer(a) @4 => std.standard.integer via ieee.numeric_std.to_integer[1]
-- ROW: resize(a * b, 8) => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std.resize[2]
-- ROW: a * b => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std."*"[1]
-- ROW: 8 @2 => std.standard.integer (from universal_integer)
-- ROW: resize(a, 8) - 1 => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std."-"[8]
-- ROW: resize(a, 8) => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std.resize[2]
-- ROW: 8 @3 => std.standard.integer (from universal_integer)
-- ROW: 1 @7 => std.standard.integer (from universal_integer)
-- ROW: '0' @2 => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'0'
-- ROW: u(3 downto 0) => ieee.numeric_std.unresolved_unsigned slice
-- ROW: 3 @7 => std.standard.integer (from universal_integer)
-- ROW: 0 @9 => std.standard.integer (from universal_integer)
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
entity e2 is end;
architecture t of e2 is
  function f(x : integer) return boolean is begin return true; end;
  function f(x : integer) return std_ulogic is begin return '1'; end;
  function g(x : integer) return std_ulogic is begin return '1'; end;
  type arr is array (0 to 3) of integer;
  function h return arr is begin return (others => 0); end;
  function h(i : integer) return integer is begin return i; end;
  function k(a : integer := 1; b : integer := 2) return integer is begin return a + b; end;
  signal a, b : unsigned(3 downto 0);
  signal s : std_logic_vector(3 downto 0);
  signal sl, y : std_logic;
  signal i : integer;
  signal bb : boolean;
begin
  y <= a(0) when g(1) else b(0);
  y <= '1' when sl and y else '0';
  bb <= a = to_unsigned(5, 4);
  bb <= to_unsigned(5, 4) = 5;
  bb <= "0000" = a;
  bb <= a = x"0";
  bb <= a /= "0000";
  y <= a(0) ?= '1';
  process
    variable v : integer;
    variable u : unsigned(7 downto 0);
  begin
    if f(1) then null; end if;
    if g(1) then null; end if;
    if sl = '1' and bb then null; end if;
    while g(2) loop exit; end loop;
    v := k;
    v := k + 1;
    v := k(b => 5);
    v := k(3);
    u := a & b;
    u := unsigned(s) & a;
    u := "0000" & a;
    u := a & "0000";
    u := x"0" & a;
    case s is
      when x"0" => null;
      when "0001" | "0010" => null;
      when others => null;
    end case;
    case a is
      when "0000" => null;
      when others => null;
    end case;
    case v is
      when 1 | 2 => null;
      when 3 to 5 => null;
      when others => null;
    end case;
    case? s is
      when "1---" => null;
      when others => null;
    end case?;
    report "a" & "b";
    report "v=" & integer'image(v) & LF & "x";
    assert a = b;
    assert to_integer(a) = 3 report "n" & to_string(a);
    v := to_integer(a) * 2 ** 2;
    v := 2 ** to_integer(a);
    u := to_unsigned(2 ** 7, 8);
    u := u + to_integer(a);
    u := resize(a * b, 8);
    u := resize(a, 8) - 1;
    u := (others => '0');
    u(3 downto 0) := a;
    wait;
  end process;
end;

-- CASE: e3 user record and numeric_std operators, access values, conversions and physical types
-- TOOLS: accept
-- ROW: 8 @1 => std.standard.integer (from universal_integer)
-- ROW: 7 @1 => std.standard.integer (from universal_integer)
-- ROW: 0 @2 => std.standard.integer (from universal_integer)
-- ROW: 1 @1 => std.standard.integer (from universal_integer)
-- ROW: 0 @3 => std.standard.integer (from universal_integer)
-- ROW: W-1 @1 => std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @2 => std.standard.integer (from universal_integer)
-- ROW: 0 @4 => std.standard.integer (from universal_integer)
-- ROW: W-1 @2 => std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @3 => std.standard.integer (from universal_integer)
-- ROW: 0 @5 => std.standard.integer (from universal_integer)
-- ROW: 0 @6 => std.standard.integer (from universal_integer)
-- ROW: 3 @1 => std.standard.integer (from universal_integer)
-- ROW: 7 @2 => std.standard.integer (from universal_integer)
-- ROW: 0 @7 => std.standard.integer (from universal_integer)
-- ROW: 3 @2 => std.standard.integer (from universal_integer)
-- ROW: 0 @9 => std.standard.integer (from universal_integer)
-- ROW: 7 @3 => std.standard.integer (from universal_integer)
-- ROW: 0 @10 => std.standard.integer (from universal_integer)
-- ROW: 1 @4 => std.standard.integer (from universal_integer)
-- ROW: 0 @11 => std.standard.integer (from universal_integer)
-- ROW: mem(1)(3) => ieee.std_logic_1164.std_ulogic index
-- ROW: mem(1) => ieee.std_logic_1164.std_ulogic_vector index
-- ROW: 1 @5 => std.standard.integer (from universal_integer)
-- ROW: 3 @3 => std.standard.integer (from universal_integer)
-- ROW: W = 8 => std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 8 @2 => std.standard.integer (from universal_integer)
-- ROW: '0' @1 => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'0'
-- ROW: W > 4 => std.standard.boolean via implicit ">" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 4 @1 => std.standard.integer (from universal_integer)
-- ROW: d(4) => ieee.std_logic_1164.std_ulogic index
-- ROW: 4 @2 => std.standard.integer (from universal_integer)
-- ROW: 0 @12 => std.standard.integer (from universal_integer)
-- ROW: W - 1 @1 => std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @6 => std.standard.integer (from universal_integer)
-- ROW: q(i) => ieee.std_logic_1164.std_ulogic index
-- ROW: d(W - 1 - i) => ieee.std_logic_1164.std_ulogic index
-- ROW: W - 1 - i => std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: W - 1 @2 => std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @7 => std.standard.integer (from universal_integer)
-- ROW: 1 @8 => std.standard.integer (from universal_integer)
-- ROW: 3 @4 => std.standard.integer (from universal_integer)
-- ROW: 1 @9 => std.standard.integer (from universal_integer)
-- ROW: 3 @5 => std.standard.integer (from universal_integer)
-- ROW: 3 @6 => std.standard.integer (from universal_integer)
-- ROW: 0 @13 => std.standard.integer (from universal_integer)
-- ROW: 3 @7 => std.standard.integer (from universal_integer)
-- ROW: 0 @14 => std.standard.integer (from universal_integer)
-- ROW: x + z => work.ops.cplx via work.ops."+"[1]
-- ROW: x = z => std.standard.boolean via work.ops."="
-- ROW: x /= z => std.standard.boolean via implicit "/=" [work.ops.cplx, work.ops.cplx] of work.ops.cplx
-- ROW: integer'(5) => std.standard.integer qualified
-- ROW: (5) => std.standard.integer (from universal_integer)
-- ROW: 5 @1 => std.standard.integer (from universal_integer)
-- ROW: ip.all + 1 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: ip.all => std.standard.integer dereference
-- ROW: 1 @10 => std.standard.integer (from universal_integer)
-- ROW: bit_vector'("1010") => std.standard.bit_vector qualified
-- ROW: vp(0) = '1' => std.standard.boolean via implicit "=" [std.standard.bit, std.standard.bit] of std.standard.bit
-- ROW: vp(0) => std.standard.bit index
-- ROW: 0 @15 => std.standard.integer (from universal_integer)
-- ROW: '1' @1 => std.standard.bit via std.standard.'1'[1]
-- ROW: vp'length => std.standard.integer (from universal_integer) attribute length
-- ROW: vp.all'length => std.standard.integer (from universal_integer) attribute length
-- ROW: vp.all => std.standard.bit_vector dereference
-- ROW: vp @4 => work.e3(rtl).vec_ptr
-- ROW: my_int(i) => work.e3(rtl).my_int conversion
-- ROW: integer(m) + integer(3.7) => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: integer(m) => std.standard.integer conversion
-- ROW: integer(3.7) => std.standard.integer conversion
-- ROW: real(5) + real(m) => std.standard.real via implicit "+" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: real(5) => std.standard.real conversion
-- ROW: real(m) => std.standard.real conversion
-- ROW: 2.0 ** i => std.standard.real via implicit "**" [std.standard.real, std.standard.integer] of std.standard.real
-- ROW: 2.0 => std.standard.real (from universal_real)
-- ROW: 1 ns * i => std.standard.time via implicit "*" [std.standard.time, std.standard.integer] of std.standard.time
-- ROW: t / 1 ps @1 => std.standard.integer (from universal_integer) via implicit "/" [std.standard.time, std.standard.time] of std.standard.time
-- ROW: real(t / 1 ps) => std.standard.real conversion
-- ROW: t / 1 ps @2 => universal_integer via implicit "/" [std.standard.time, std.standard.time] of std.standard.time
-- ROW: 3 mm + 5 um => work.ops.distance via implicit "+" [work.ops.distance, work.ops.distance] of work.ops.distance
-- ROW: dd / 1 um => std.standard.integer (from universal_integer) via implicit "/" [work.ops.distance, work.ops.distance] of work.ops.distance
-- ROW: 2 * 1 mm => work.ops.distance via implicit "*" [std.standard.integer, work.ops.distance] of work.ops.distance
-- ROW: 2 @1 => std.standard.integer (from universal_integer)
-- ROW: string(ca) => std.standard.string conversion
-- ROW: char_arr(s) => work.e3(rtl).char_arr conversion
-- ROW: std_logic_vector(sg) => ieee.std_logic_1164.std_ulogic_vector conversion
-- ROW: signed(sv) => ieee.numeric_std.unresolved_signed conversion
-- ROW: bv sll 1 => std.standard.bit_vector via implicit "sll" [std.standard.bit_vector, std.standard.integer] of std.standard.bit_vector
-- ROW: 1 @11 => std.standard.integer (from universal_integer)
-- ROW: bv rol 2 => std.standard.bit_vector via implicit "rol" [std.standard.bit_vector, std.standard.integer] of std.standard.bit_vector
-- ROW: 2 @2 => std.standard.integer (from universal_integer)
-- ROW: not bv => std.standard.bit_vector via implicit "not" [std.standard.bit_vector] of std.standard.bit_vector
-- ROW: minimum(1, i) => std.standard.integer via implicit minimum [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @12 => std.standard.integer (from universal_integer)
-- ROW: maximum(i, 2) => std.standard.integer via implicit maximum [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @3 => std.standard.integer (from universal_integer)
-- ROW: to_string(i)(1 to 3) => std.standard.string slice
-- ROW: to_string(i) => std.standard.string via implicit to_string [std.standard.integer] of std.standard.integer
-- ROW: 1 @13 => std.standard.integer (from universal_integer)
-- ROW: 3 @8 => std.standard.integer (from universal_integer)
-- ROW: ?? bv(0) => condition via implicit "??" [std.standard.bit] of std.standard.bit
-- ROW: bv(0) => std.standard.bit index
-- ROW: 0 @16 => std.standard.integer (from universal_integer)
-- ROW: INIT = x"00" => std.standard.boolean via implicit "=" [ieee.std_logic_1164.std_ulogic_vector, ieee.std_logic_1164.std_ulogic_vector] of ieee.std_logic_1164.std_ulogic_vector
-- ROW: mem'length + mem(0)'length => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: mem'length => std.standard.integer (from universal_integer) attribute length
-- ROW: mem(0)'length => std.standard.integer (from universal_integer) attribute length
-- ROW: mem(0) => ieee.std_logic_1164.std_ulogic_vector index
-- ROW: 0 @17 => std.standard.integer (from universal_integer)
-- ROW: mem'range => std.standard.integer attribute range
-- ROW: mem(k)(3 downto 0) => ieee.std_logic_1164.std_ulogic_vector slice
-- ROW: mem(k) => ieee.std_logic_1164.std_ulogic_vector index
-- ROW: 3 @9 => std.standard.integer (from universal_integer)
-- ROW: 0 @18 => std.standard.integer (from universal_integer)
-- ROW: real'high => std.standard.real attribute high
-- ROW: now => std.standard.time via std.standard.now
-- ROW: r = '1' or sel(0) = '0' => std.standard.boolean via implicit "or" [std.standard.boolean, std.standard.boolean] of std.standard.boolean
-- ROW: r = '1' => std.standard.boolean via implicit "=" [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic] of ieee.std_logic_1164.std_ulogic
-- ROW: '1' @2 => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'1'
-- ROW: sel(0) = '0' => std.standard.boolean via implicit "=" [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic] of ieee.std_logic_1164.std_ulogic
-- ROW: sel(0) => ieee.std_logic_1164.std_ulogic index
-- ROW: 0 @19 => std.standard.integer (from universal_integer)
-- ROW: '0' @2 => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'0'
-- ROW: b xor (u1(0) = '1') => std.standard.boolean via implicit "xor" [std.standard.boolean, std.standard.boolean] of std.standard.boolean
-- ROW: u1(0) = '1' => std.standard.boolean via implicit "=" [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic] of ieee.std_logic_1164.std_ulogic
-- ROW: u1(0) => ieee.std_logic_1164.std_ulogic index
-- ROW: 0 @20 => std.standard.integer (from universal_integer)
-- ROW: '1' @3 => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'1'
-- ROW: sel = "00" => std.standard.boolean via implicit "=" [ieee.std_logic_1164.std_ulogic_vector, ieee.std_logic_1164.std_ulogic_vector] of ieee.std_logic_1164.std_ulogic_vector
-- ROW: to_integer(unsigned(sel)) => std.standard.integer via ieee.numeric_std.to_integer[1]
-- ROW: unsigned(sel) => ieee.numeric_std.unresolved_unsigned conversion
-- ROW: W - 1 @3 => std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @14 => std.standard.integer (from universal_integer)
-- ROW: "w=" & integer'image(W) => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(W) => std.standard.string attribute image
-- ROW: note => std.standard.severity_level via std.standard.note
-- ROW: l.re + r.re => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: l.re @1 => std.standard.integer element re
-- ROW: l @1 => work.ops.cplx
-- ROW: r.re @1 => std.standard.integer element re
-- ROW: r @1 => work.ops.cplx
-- ROW: l.im + r.im => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: l.im => std.standard.integer element im
-- ROW: l @2 => work.ops.cplx
-- ROW: r.im => std.standard.integer element im
-- ROW: r @2 => work.ops.cplx
-- ROW: l.re = r.re => std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: l.re @2 => std.standard.integer element re
-- ROW: r.re @2 => std.standard.integer element re
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
package ops is
  type cplx is record re, im : integer; end record;
  function "+" (l, r : cplx) return cplx;
  function "=" (l, r : cplx) return boolean;
  function "+" (l : unsigned; r : unsigned) return unsigned;
  type distance is range 0 to 1e9 units um; mm = 1000 um; m = 1000 mm; end units;
end package;
package body ops is
  function "+" (l, r : cplx) return cplx is begin return (l.re + r.re, l.im + r.im); end;
  function "=" (l, r : cplx) return boolean is begin return l.re = r.re; end;
  function "+" (l : unsigned; r : unsigned) return unsigned is begin return l; end;
end package body;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.ops.all;
entity e3 is
  generic (W : natural := 8; INIT : std_logic_vector(7 downto 0) := x"00");
  port (clk : in std_logic; sel : in std_logic_vector(1 downto 0); d : in std_logic_vector(W-1 downto 0); q : out std_logic_vector(W-1 downto 0));
end entity;
architecture rtl of e3 is
  type mem_t is array (0 to 3) of std_logic_vector(7 downto 0);
  type int_ptr is access integer;
  type vec_ptr is access bit_vector;
  type my_int is range 0 to 255;
  type char_arr is array (positive range <>) of character;
  signal mem : mem_t;
  signal x, z : cplx;
  signal u1, u2 : unsigned(3 downto 0);
  signal bv : bit_vector(7 downto 0);
  signal r : std_logic;
  signal dist : distance;
  signal o : std_logic_vector(1 downto 0);
begin
  with sel select o <= "00" when "00", "11" when others;
  r <= mem(1)(3);
  q <= d when W = 8 else (others => '0');
  g1: if W > 4 generate
    r <= d(4);
  end generate;
  g2: for i in 0 to W - 1 generate
    q(i) <= d(W - 1 - i);
  end generate;
  process (clk)
    variable c : cplx;
    variable b : boolean;
    variable ip : int_ptr;
    variable vp : vec_ptr;
    variable i : integer;
    variable m : my_int;
    variable re : real;
    variable t : time;
    variable ca : char_arr(1 to 3);
    variable s : string(1 to 3);
    variable sv : std_logic_vector(3 downto 0);
    variable sg : signed(3 downto 0);
    variable dd : distance;
  begin
    c := x + z;
    b := x = z;
    b := x /= z;
    ip := new integer'(5);
    i := ip.all + 1;
    vp := new bit_vector'("1010");
    b := vp(0) = '1';
    i := vp'length;
    i := vp.all'length;
    m := my_int(i);
    i := integer(m) + integer(3.7);
    re := real(5) + real(m);
    re := 2.0 ** i;
    t := 1 ns * i;
    i := t / 1 ps;
    re := real(t / 1 ps);
    dd := 3 mm + 5 um;
    i := dd / 1 um;
    dd := 2 * 1 mm;
    s := string(ca);
    ca := char_arr(s);
    sv := std_logic_vector(sg);
    sg := signed(sv);
    bv <= bv sll 1;
    bv <= bv rol 2;
    bv <= not bv;
    i := minimum(1, i);
    i := maximum(i, 2);
    s := to_string(i)(1 to 3);
    if bv(0) then null; end if;
    if INIT = x"00" then null; end if;
    i := mem'length + mem(0)'length;
    for k in mem'range loop sv := mem(k)(3 downto 0); end loop;
    re := real'high;
    t := now;
    b := r = '1' or sel(0) = '0';
    b := b xor (u1(0) = '1');
    b := sel = "00";
    i := to_integer(unsigned(sel));
    i := W - 1;
    report "w=" & integer'image(W) severity note;
  end process;
end architecture;

-- CASE: a1 numeric_std arithmetic, relations and concatenation, attributes and matching relations
-- TOOLS: accept
-- ROW: 7 @1 => std.standard.integer (from universal_integer)
-- ROW: 0 @1 => std.standard.integer (from universal_integer)
-- ROW: 7 @2 => std.standard.integer (from universal_integer)
-- ROW: 0 @2 => std.standard.integer (from universal_integer)
-- ROW: 7 @3 => std.standard.integer (from universal_integer)
-- ROW: 0 @3 => std.standard.integer (from universal_integer)
-- ROW: 7 @4 => std.standard.integer (from universal_integer)
-- ROW: 0 @4 => std.standard.integer (from universal_integer)
-- ROW: 8 @1 => std.standard.integer (from universal_integer)
-- ROW: 2.5 * 2.0 + 1.0 => std.standard.real via implicit "+" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: 2.5 * 2.0 => std.standard.real via implicit "*" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: 2.5 @1 => std.standard.real (from universal_real)
-- ROW: 2.0 => std.standard.real (from universal_real)
-- ROW: 1.0 => std.standard.real (from universal_real)
-- ROW: 2 ** 3 + 7 / 2 mod 3 rem 2 - abs (-4) => std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 ** 3 + 7 / 2 mod 3 rem 2 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 ** 3 => std.standard.integer via implicit "**" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @1 => std.standard.integer (from universal_integer)
-- ROW: 3 @1 => std.standard.integer (from universal_integer)
-- ROW: 7 / 2 mod 3 rem 2 => std.standard.integer via implicit "rem" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 7 / 2 mod 3 => std.standard.integer via implicit "mod" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 7 / 2 => std.standard.integer via implicit "/" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 7 @5 => std.standard.integer (from universal_integer)
-- ROW: 2 @2 => std.standard.integer (from universal_integer)
-- ROW: 3 @2 => std.standard.integer (from universal_integer)
-- ROW: 2 @3 => std.standard.integer (from universal_integer)
-- ROW: abs (-4) => std.standard.integer via implicit "abs" [std.standard.integer] of std.standard.integer
-- ROW: -4 => std.standard.integer via implicit "-" [std.standard.integer] of std.standard.integer
-- ROW: 4 @1 => std.standard.integer (from universal_integer)
-- ROW: 10 ns * 2 + 3 ps => std.standard.time via implicit "+" [std.standard.time, std.standard.time] of std.standard.time
-- ROW: 10 ns * 2 => std.standard.time via implicit "*" [std.standard.time, std.standard.integer] of std.standard.time
-- ROW: 2 @4 => std.standard.integer (from universal_integer)
-- ROW: 2 * 5 ns => std.standard.time via implicit "*" [std.standard.integer, std.standard.time] of std.standard.time
-- ROW: 2 @5 => std.standard.integer (from universal_integer)
-- ROW: 5 ns / 2 => std.standard.time via implicit "/" [std.standard.time, std.standard.integer] of std.standard.time
-- ROW: 2 @6 => std.standard.integer (from universal_integer)
-- ROW: 10 ns / 1 ps => std.standard.integer (from universal_integer) via implicit "/" [std.standard.time, std.standard.time] of std.standard.time
-- ROW: real(I) * 1.5 => std.standard.real via implicit "*" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: real(I) => std.standard.real conversion
-- ROW: 1.5 => std.standard.real (from universal_real)
-- ROW: integer(RR) => std.standard.integer conversion
-- ROW: 2.5 * 1 ns => std.standard.time via implicit "*" [std.standard.real, std.standard.time] of std.standard.time
-- ROW: 2.5 @2 => std.standard.real (from universal_real)
-- ROW: 7 @6 => std.standard.integer (from universal_integer)
-- ROW: 0 @5 => std.standard.integer (from universal_integer)
-- ROW: 15 => std.standard.integer (from universal_integer)
-- ROW: 0 @6 => std.standard.integer (from universal_integer)
-- ROW: 3 @3 => std.standard.integer (from universal_integer)
-- ROW: 0 @7 => std.standard.integer (from universal_integer)
-- ROW: 1 @1 => std.standard.integer (from universal_integer)
-- ROW: 4 @2 => std.standard.integer (from universal_integer)
-- ROW: 0 @8 => std.standard.integer (from universal_integer)
-- ROW: x @1 => std.standard.integer
-- ROW: 8 @2 => std.standard.integer (from universal_integer)
-- ROW: 0 @9 => std.standard.integer (from universal_integer)
-- ROW: 0 @10 => std.standard.integer (from universal_integer)
-- ROW: 3 @4 => std.standard.integer (from universal_integer)
-- ROW: rising_edge(clk) => std.standard.boolean via ieee.std_logic_1164.rising_edge
-- ROW: to_integer(unsigned'("1010")) => std.standard.integer via ieee.numeric_std.to_integer[1]
-- ROW: unsigned'("1010") => ieee.numeric_std.unresolved_unsigned qualified
-- ROW: to_integer(a) => std.standard.integer via ieee.numeric_std.to_integer[1]
-- ROW: to_integer(s) + 1 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: to_integer(s) => std.standard.integer via ieee.numeric_std.to_integer[2]
-- ROW: 1 @2 => std.standard.integer (from universal_integer)
-- ROW: a = "0000" => std.standard.boolean via ieee.numeric_std."="[1]
-- ROW: slv = x"00" => std.standard.boolean via implicit "=" [ieee.std_logic_1164.std_ulogic_vector, ieee.std_logic_1164.std_ulogic_vector] of ieee.std_logic_1164.std_ulogic_vector
-- ROW: a = 3 => std.standard.boolean via ieee.numeric_std."="[5]
-- ROW: 3 @5 => std.standard.integer (from universal_integer)
-- ROW: 3 = a => std.standard.boolean via ieee.numeric_std."="[3]
-- ROW: 3 @6 => std.standard.integer (from universal_integer)
-- ROW: resize(a + b, N) => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std.resize[2]
-- ROW: a + b @1 => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std."+"[1]
-- ROW: resize(a + b, u'length) => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std.resize[2]
-- ROW: a + b @2 => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std."+"[1]
-- ROW: u'length => std.standard.integer (from universal_integer) attribute length
-- ROW: resize(a, 9) + b => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std."+"[1]
-- ROW: resize(a, 9) => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std.resize[2]
-- ROW: 9 => std.standard.integer (from universal_integer)
-- ROW: shift_left(a, 2) => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std.shift_left[1]
-- ROW: 2 @7 => std.standard.integer (from universal_integer)
-- ROW: a + 1 => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std."+"[7]
-- ROW: 1 @3 => std.standard.integer (from universal_integer)
-- ROW: 1 + a => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std."+"[8]
-- ROW: 1 @4 => std.standard.integer (from universal_integer)
-- ROW: a sll 2 => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std."sll"[1]
-- ROW: 2 @8 => std.standard.integer (from universal_integer)
-- ROW: a(3 downto 0) & b(3 downto 0) => ieee.numeric_std.unresolved_unsigned via implicit "&" [ieee.numeric_std.unresolved_unsigned, ieee.numeric_std.unresolved_unsigned] of ieee.numeric_std.unresolved_unsigned
-- ROW: a(3 downto 0) => ieee.numeric_std.unresolved_unsigned slice
-- ROW: 3 @7 => std.standard.integer (from universal_integer)
-- ROW: 0 @11 => std.standard.integer (from universal_integer)
-- ROW: b(3 downto 0) => ieee.numeric_std.unresolved_unsigned slice
-- ROW: 3 @8 => std.standard.integer (from universal_integer)
-- ROW: 0 @12 => std.standard.integer (from universal_integer)
-- ROW: a(6 downto 0) & '0' => ieee.numeric_std.unresolved_unsigned via implicit "&" [ieee.numeric_std.unresolved_unsigned, ieee.std_logic_1164.std_ulogic] of ieee.numeric_std.unresolved_unsigned
-- ROW: a(6 downto 0) @1 => ieee.numeric_std.unresolved_unsigned slice
-- ROW: 6 @1 => std.standard.integer (from universal_integer)
-- ROW: 0 @13 => std.standard.integer (from universal_integer)
-- ROW: '0' @1 => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'0'
-- ROW: '1' & a(6 downto 0) => ieee.numeric_std.unresolved_unsigned via implicit "&" [ieee.std_logic_1164.std_ulogic, ieee.numeric_std.unresolved_unsigned] of ieee.numeric_std.unresolved_unsigned
-- ROW: '1' @1 => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'1'
-- ROW: a(6 downto 0) @2 => ieee.numeric_std.unresolved_unsigned slice
-- ROW: 6 @2 => std.standard.integer (from universal_integer)
-- ROW: 0 @14 => std.standard.integer (from universal_integer)
-- ROW: slv & slv => ieee.std_logic_1164.std_ulogic_vector via implicit "&" [ieee.std_logic_1164.std_ulogic_vector, ieee.std_logic_1164.std_ulogic_vector] of ieee.std_logic_1164.std_ulogic_vector
-- ROW: "00000000" & slv => ieee.std_logic_1164.std_ulogic_vector via implicit "&" [ieee.std_logic_1164.std_ulogic_vector, ieee.std_logic_1164.std_ulogic_vector] of ieee.std_logic_1164.std_ulogic_vector
-- ROW: slv & x"AB" => ieee.std_logic_1164.std_ulogic_vector via implicit "&" [ieee.std_logic_1164.std_ulogic_vector, ieee.std_logic_1164.std_ulogic_vector] of ieee.std_logic_1164.std_ulogic_vector
-- ROW: std_logic_vector(a) => ieee.std_logic_1164.std_ulogic_vector conversion
-- ROW: std_logic_vector(unsigned(slv) + 1) => ieee.std_logic_1164.std_ulogic_vector conversion
-- ROW: unsigned(slv) + 1 => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std."+"[7]
-- ROW: unsigned(slv) => ieee.numeric_std.unresolved_unsigned conversion
-- ROW: 1 @5 => std.standard.integer (from universal_integer)
-- ROW: std_logic_vector(to_unsigned(n, 8)) => ieee.std_logic_1164.std_ulogic_vector conversion
-- ROW: to_unsigned(n, 8) => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std.to_unsigned[1]
-- ROW: 8 @3 => std.standard.integer (from universal_integer)
-- ROW: std_logic_vector(to_signed(-3, y'length)) => ieee.std_logic_1164.std_ulogic_vector conversion
-- ROW: to_signed(-3, y'length) => ieee.numeric_std.unresolved_signed via ieee.numeric_std.to_signed[1]
-- ROW: -3 => std.standard.integer via implicit "-" [std.standard.integer] of std.standard.integer
-- ROW: 3 @9 => std.standard.integer (from universal_integer)
-- ROW: y'length => std.standard.integer (from universal_integer) attribute length
-- ROW: to_bitvector(slv(3 downto 0)) => std.standard.bit_vector via ieee.std_logic_1164.to_bitvector
-- ROW: slv(3 downto 0) => ieee.std_logic_1164.std_ulogic_vector slice
-- ROW: 3 @10 => std.standard.integer (from universal_integer)
-- ROW: 0 @15 => std.standard.integer (from universal_integer)
-- ROW: "ab" & "cd" => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: 'a' & "bcd" => std.standard.string via implicit "&" [std.standard.character, std.standard.string] of std.standard.string
-- ROW: 'a' @1 => std.standard.character via std.standard.'a'
-- ROW: '1' @2 => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'1'
-- ROW: a > b => std.standard.boolean via ieee.numeric_std.">"[1]
-- ROW: '0' @2 => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'0'
-- ROW: a(0) and b(1) => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164."and"[1]
-- ROW: a(0) @1 => ieee.std_logic_1164.std_ulogic index
-- ROW: 0 @16 => std.standard.integer (from universal_integer)
-- ROW: b(1) => ieee.std_logic_1164.std_ulogic index
-- ROW: 1 @6 => std.standard.integer (from universal_integer)
-- ROW: slv(0) xor '1' => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164."xor"[1]
-- ROW: slv(0) @1 => ieee.std_logic_1164.std_ulogic index
-- ROW: 0 @17 => std.standard.integer (from universal_integer)
-- ROW: '1' @3 => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'1'
-- ROW: a'length = 8 => std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- ROW: a'length => universal_integer attribute length
-- ROW: a'high + a'low => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: a'high => std.standard.integer attribute high
-- ROW: a'low => std.standard.integer attribute low
-- ROW: slv'left => std.standard.integer attribute left
-- ROW: clk'event and clk = '1' => std.standard.boolean via implicit "and" [std.standard.boolean, std.standard.boolean] of std.standard.boolean
-- ROW: clk'event => std.standard.boolean attribute event
-- ROW: clk = '1' => std.standard.boolean via implicit "=" [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic] of ieee.std_logic_1164.std_ulogic
-- ROW: '1' @4 => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'1'
-- ROW: character'pos('a') => std.standard.integer (from universal_integer) attribute pos
-- ROW: 'a' @2 => std.standard.character via std.standard.'a'
-- ROW: std_logic'val(2) => ieee.std_logic_1164.std_ulogic attribute val
-- ROW: integer'high => std.standard.integer attribute high
-- ROW: f(3)(0) => std.standard.integer index
-- ROW: f(3) @1 => work.a1(rtl).arr_t via work.a1(rtl).f
-- ROW: 3 @11 => std.standard.integer (from universal_integer)
-- ROW: 0 @18 => std.standard.integer (from universal_integer)
-- ROW: q(0 to 0) => work.a1(rtl).arr_t slice
-- ROW: 0 @19 => std.standard.integer (from universal_integer)
-- ROW: 0 @20 => std.standard.integer (from universal_integer)
-- ROW: f(3)(0 to 0) => work.a1(rtl).arr_t slice
-- ROW: f(3) @2 => work.a1(rtl).arr_t via work.a1(rtl).f
-- ROW: 3 @12 => std.standard.integer (from universal_integer)
-- ROW: 0 @21 => std.standard.integer (from universal_integer)
-- ROW: 0 @22 => std.standard.integer (from universal_integer)
-- ROW: not sl => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164."not"[1]
-- ROW: -n + 2 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: -n => std.standard.integer via implicit "-" [std.standard.integer] of std.standard.integer
-- ROW: 2 @10 => std.standard.integer (from universal_integer)
-- ROW: - 2 ** 2 => std.standard.integer via implicit "-" [std.standard.integer] of std.standard.integer
-- ROW: 2 ** 2 => std.standard.integer via implicit "**" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @11 => std.standard.integer (from universal_integer)
-- ROW: 2 @12 => std.standard.integer (from universal_integer)
-- ROW: slv(0) ?= '1' => ieee.std_logic_1164.std_ulogic via implicit "?=" [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic] of ieee.std_logic_1164.std_ulogic
-- ROW: slv(0) @2 => ieee.std_logic_1164.std_ulogic index
-- ROW: 0 @23 => std.standard.integer (from universal_integer)
-- ROW: '1' @5 => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'1'
-- ROW: slv(0) ?/= '1' => ieee.std_logic_1164.std_ulogic via implicit "?/=" [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic] of ieee.std_logic_1164.std_ulogic
-- ROW: slv(0) @3 => ieee.std_logic_1164.std_ulogic index
-- ROW: 0 @24 => std.standard.integer (from universal_integer)
-- ROW: '1' @6 => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'1'
-- ROW: slv(0) ?< '1' => ieee.std_logic_1164.std_ulogic via implicit "?<" [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic] of ieee.std_logic_1164.std_ulogic
-- ROW: slv(0) @4 => ieee.std_logic_1164.std_ulogic index
-- ROW: 0 @25 => std.standard.integer (from universal_integer)
-- ROW: '1' @7 => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'1'
-- ROW: ?? slv(0) => condition via ieee.std_logic_1164."??"
-- ROW: slv(0) @5 => ieee.std_logic_1164.std_ulogic index
-- ROW: 0 @26 => std.standard.integer (from universal_integer)
-- ROW: ?? a(0) and b(0) => condition via ieee.std_logic_1164."??"
-- ROW: a(0) and b(0) => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164."and"[1]
-- ROW: a(0) @2 => ieee.std_logic_1164.std_ulogic index
-- ROW: 0 @27 => std.standard.integer (from universal_integer)
-- ROW: b(0) => ieee.std_logic_1164.std_ulogic index
-- ROW: 0 @28 => std.standard.integer (from universal_integer)
-- ROW: ?? sl => std.standard.boolean via ieee.std_logic_1164."??"
-- ROW: (slv ?= x"00") = '1' => std.standard.boolean via implicit "=" [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic] of ieee.std_logic_1164.std_ulogic
-- ROW: slv ?= x"00" => ieee.std_logic_1164.std_ulogic via implicit "?=" [ieee.std_logic_1164.std_ulogic_vector, ieee.std_logic_1164.std_ulogic_vector] of ieee.std_logic_1164.std_ulogic_vector
-- ROW: '1' @8 => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'1'
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
entity a1 is
  port (clk : in std_logic; a, b : in unsigned(7 downto 0); s : in signed(7 downto 0);
        slv : in std_logic_vector(7 downto 0); y : out std_logic_vector(7 downto 0));
end entity;
architecture rtl of a1 is
  constant N : natural := 8;
  constant R : real := 2.5 * 2.0 + 1.0;
  constant I : integer := 2 ** 3 + 7 / 2 mod 3 rem 2 - abs (-4);
  constant T : time := 10 ns * 2 + 3 ps;
  constant T2 : time := 2 * 5 ns;
  constant T3 : time := 5 ns / 2;
  constant K : integer := 10 ns / 1 ps;
  constant RR : real := real(I) * 1.5;
  constant II : integer := integer(RR);
  constant TR : time := 1.5 ns;
  constant TM : time := 2.5 * 1 ns;
  signal u : unsigned(7 downto 0);
  signal v : std_logic_vector(15 downto 0);
  signal bv : bit_vector(3 downto 0);
  signal str : string(1 to 4);
  signal b1 : boolean;
  signal sl : std_logic;
  type arr_t is array (natural range <>) of integer;
  function f(x : integer) return arr_t is begin return (0 => x); end function;
begin
  process (clk)
    variable n : integer;
    variable x : unsigned(8 downto 0);
    variable q : arr_t(0 to 3);
  begin
    if rising_edge(clk) then
      n := to_integer(unsigned'("1010"));
      n := to_integer(a);
      n := to_integer(s) + 1;
      b1 <= a = "0000";
      b1 <= slv = x"00";
      b1 <= a = 3;
      b1 <= 3 = a;
      u <= resize(a + b, N);
      u <= resize(a + b, u'length);
      x := resize(a, 9) + b;
      u <= shift_left(a, 2);
      u <= a + 1;
      u <= 1 + a;
      u <= a sll 2;
      u <= a(3 downto 0) & b(3 downto 0);
      u <= a(6 downto 0) & '0';
      u <= '1' & a(6 downto 0);
      v <= slv & slv;
      v <= "00000000" & slv;
      v <= slv & x"AB";
      y <= std_logic_vector(a);
      y <= std_logic_vector(unsigned(slv) + 1);
      y <= std_logic_vector(to_unsigned(n, 8));
      y <= std_logic_vector(to_signed(-3, y'length));
      bv <= "0101";
      bv <= to_bitvector(slv(3 downto 0));
      str <= "abcd";
      str <= "ab" & "cd";
      str <= 'a' & "bcd";
      sl <= '1' when a > b else '0';
      sl <= a(0) and b(1);
      sl <= slv(0) xor '1';
      b1 <= a'length = 8;
      n := a'high + a'low;
      n := slv'left;
      b1 <= clk'event and clk = '1';
      n := character'pos('a');
      sl <= std_logic'val(2);
      n := integer'high;
      n := f(3)(0);
      q(0 to 0) := f(3)(0 to 0);
      sl <= not sl;
      n := -n + 2;
      n := - 2 ** 2;
      sl <= slv(0) ?= '1';
      sl <= slv(0) ?/= '1';
      sl <= slv(0) ?< '1';
      if slv(0) then null; end if;
      if a(0) and b(0) then null; end if;
      b1 <= ?? sl;
      if (slv ?= x"00") = '1' then null; end if;
    end if;
  end process;
end architecture;

-- CASE: a2 overloaded literals, functions and procedures, user operators, aliases
-- TOOLS: accept
-- ROW: 0 @1 => std.standard.integer (from universal_integer)
-- ROW: 3 @1 => std.standard.integer (from universal_integer)
-- ROW: 0 @2 => std.standard.integer (from universal_integer)
-- ROW: 3 @2 => std.standard.integer (from universal_integer)
-- ROW: 0 @3 => std.standard.integer (from universal_integer)
-- ROW: 3 @3 => std.standard.integer (from universal_integer)
-- ROW: 7 => std.standard.integer (from universal_integer)
-- ROW: 0 @4 => std.standard.integer (from universal_integer)
-- ROW: 1 @1 => std.standard.integer (from universal_integer)
-- ROW: 1.0 @1 => std.standard.real (from universal_real)
-- ROW: 2 @1 => std.standard.integer (from universal_integer)
-- ROW: a + b => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: color'val(color'pos(l) + r) => work.a2(t).color attribute val
-- ROW: color'pos(l) + r => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: color'pos(l) => std.standard.integer (from universal_integer) attribute pos
-- ROW: 0 @5 => std.standard.integer (from universal_integer)
-- ROW: 0 @6 => std.standard.integer (from universal_integer)
-- ROW: 2 @2 => std.standard.integer (from universal_integer)
-- ROW: red @1 => work.a2(t).light via work.a2(t).red[2]
-- ROW: red @2 => work.a2(t).color via work.a2(t).red[1]
-- ROW: 1 @2 => std.standard.integer (from universal_integer)
-- ROW: 2 @3 => std.standard.integer (from universal_integer)
-- ROW: 3 @4 => std.standard.integer (from universal_integer)
-- ROW: 4 @1 => std.standard.integer (from universal_integer)
-- ROW: real_arr(ia) => work.a2(t).real_arr conversion
-- ROW: word'(x"AB") => std.standard.bit_vector qualified
-- ROW: '1' @1 => std.standard.bit via std.standard.'1'[1]
-- ROW: g @1 => std.standard.integer via work.a2(t).g[1]
-- ROW: g @2 => std.standard.real via work.a2(t).g[2]
-- ROW: gg => std.standard.integer via work.a2(t).g[1]
-- ROW: h(1) => std.standard.integer via work.a2(t).h
-- ROW: 1 @3 => std.standard.integer (from universal_integer)
-- ROW: h(b => 3, a => 1) => std.standard.integer via work.a2(t).h
-- ROW: 3 @5 => std.standard.integer (from universal_integer)
-- ROW: 1 @4 => std.standard.integer (from universal_integer)
-- ROW: h(a => 1) => std.standard.integer via work.a2(t).h
-- ROW: 1 @5 => std.standard.integer (from universal_integer)
-- ROW: cnt @1 => std.standard.integer via work.a2(t).cnt
-- ROW: cnt + 1 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: cnt @2 => std.standard.integer via work.a2(t).cnt
-- ROW: 1 @6 => std.standard.integer (from universal_integer)
-- ROW: red @3 => work.a2(t).color via work.a2(t).red[1]
-- ROW: sc + 1 => work.a2(t).color via work.a2(t)."+"
-- ROW: 1 @7 => std.standard.integer (from universal_integer)
-- ROW: p(red) => procedure via work.a2(t).p[2]
-- ROW: red @4 => work.a2(t).color via work.a2(t).red[1]
-- ROW: p(3) => procedure via work.a2(t).p[1]
-- ROW: 3 @6 => std.standard.integer (from universal_integer)
-- ROW: p(x => green) => procedure via work.a2(t).p[2]
-- ROW: green => work.a2(t).color via work.a2(t).green[1]
-- ROW: 3 and 4 => std.standard.integer via work.a2(t)."and"
-- ROW: 3 @7 => std.standard.integer (from universal_integer)
-- ROW: 4 @2 => std.standard.integer (from universal_integer)
-- ROW: true and false => std.standard.boolean via implicit "and" [std.standard.boolean, std.standard.boolean] of std.standard.boolean
-- ROW: true => std.standard.boolean via std.standard.true
-- ROW: false => std.standard.boolean via std.standard.false
-- ROW: rec'(x => 1, c => red) => work.a2(t).rec qualified
-- ROW: 1 @8 => std.standard.integer (from universal_integer)
-- ROW: red @5 => work.a2(t).color via work.a2(t).red[1]
-- ROW: rp.all.x @1 => std.standard.integer element x
-- ROW: rp.all @1 => work.a2(t).rec dereference
-- ROW: 1 @9 => std.standard.integer (from universal_integer)
-- ROW: rp.x @1 => std.standard.integer element x
-- ROW: 2 @4 => std.standard.integer (from universal_integer)
-- ROW: rp.all.x + rp.x => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: rp.all.x @2 => std.standard.integer element x
-- ROW: rp.all @2 => work.a2(t).rec dereference
-- ROW: rp.x @2 => std.standard.integer element x
-- ROW: ra2(1).x @1 => std.standard.integer element x
-- ROW: ra2(1) @1 => work.a2(t).rec index
-- ROW: 1 @10 => std.standard.integer (from universal_integer)
-- ROW: 3 @8 => std.standard.integer (from universal_integer)
-- ROW: ra2(1).x @2 => std.standard.integer element x
-- ROW: ra2(1) @2 => work.a2(t).rec index
-- ROW: 1 @11 => std.standard.integer (from universal_integer)
-- ROW: r.c => work.a2(t).color element c
-- ROW: blue @1 => work.a2(t).color via work.a2(t).blue
-- ROW: 'a' @1 => std.standard.character via std.standard.'a'
-- ROW: sv(0) = 'a' => std.standard.boolean via implicit "=" [work.a2(t).ch2, work.a2(t).ch2] of work.a2(t).ch2
-- ROW: sv(0) => work.a2(t).ch2 index
-- ROW: 0 @7 => std.standard.integer (from universal_integer)
-- ROW: 'a' @2 => work.a2(t).ch2 via work.a2(t).'a'
-- ROW: sv = "abx" => std.standard.boolean via implicit "=" [work.a2(t).ch2_vec, work.a2(t).ch2_vec] of work.a2(t).ch2_vec
-- ROW: c1 = red => std.standard.boolean via implicit "=" [work.a2(t).light, work.a2(t).light] of work.a2(t).light
-- ROW: red @6 => work.a2(t).light via work.a2(t).red[2]
-- ROW: c2 /= blue => std.standard.boolean via implicit "/=" [work.a2(t).color, work.a2(t).color] of work.a2(t).color
-- ROW: blue @2 => work.a2(t).color via work.a2(t).blue
-- ROW: r = r => std.standard.boolean via implicit "=" [work.a2(t).rec, work.a2(t).rec] of work.a2(t).rec
-- ROW: ra2 = ra2 => std.standard.boolean via implicit "=" [work.a2(t).rec_arr, work.a2(t).rec_arr] of work.a2(t).rec_arr
-- ROW: rp = null => std.standard.boolean via implicit "=" [work.a2(t).rec_ptr, work.a2(t).rec_ptr] of work.a2(t).rec_ptr
-- ROW: 1.0 < 2.0 => std.standard.boolean via implicit "<" [universal_real, universal_real] of universal_real
-- ROW: 3 ns > 2 ns => std.standard.boolean via implicit ">" [std.standard.time, std.standard.time] of std.standard.time
-- ROW: w = x"AB" => std.standard.boolean via implicit "=" [std.standard.bit_vector, std.standard.bit_vector] of std.standard.bit_vector
-- ROW: w(0) = '1' => std.standard.boolean via implicit "=" [std.standard.bit, std.standard.bit] of std.standard.bit
-- ROW: w(0) => std.standard.bit index
-- ROW: 0 @8 => std.standard.integer (from universal_integer)
-- ROW: '1' @2 => std.standard.bit via std.standard.'1'[1]
-- ROW: w4 = '1' => std.standard.boolean via implicit "=" [std.standard.bit, std.standard.bit] of std.standard.bit
-- ROW: '1' @3 => std.standard.bit via std.standard.'1'[1]
-- ROW: character'pos(cc) => std.standard.integer (from universal_integer) attribute pos
-- ROW: character'val(65) => std.standard.character attribute val
-- ROW: color'pos(red) => std.standard.integer (from universal_integer) attribute pos
-- ROW: red @7 => work.a2(t).color via work.a2(t).red[1]
-- ROW: light'pos(red) => std.standard.integer (from universal_integer) attribute pos
-- ROW: red @8 => work.a2(t).light via work.a2(t).red[2]
-- ROW: 1.0 / 3.0 + real(i) => std.standard.real via implicit "+" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: 1.0 / 3.0 => std.standard.real via implicit "/" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: 1.0 @3 => std.standard.real (from universal_real)
-- ROW: 3.0 => std.standard.real (from universal_real)
-- ROW: real(i) => std.standard.real conversion
-- ROW: 5 / 2 * 3 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 5 / 2 => std.standard.integer via implicit "/" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 5 => std.standard.integer (from universal_integer)
-- ROW: 2 @5 => std.standard.integer (from universal_integer)
-- ROW: 3 @9 => std.standard.integer (from universal_integer)
-- ROW: 2.0 ** 3 => std.standard.real via implicit "**" [std.standard.real, std.standard.integer] of std.standard.real
-- ROW: 2.0 @2 => std.standard.real (from universal_real)
-- ROW: 3 @10 => std.standard.integer (from universal_integer)
-- ROW: 2.0 ** (-1) => std.standard.real via implicit "**" [std.standard.real, std.standard.integer] of std.standard.real
-- ROW: 2.0 @3 => std.standard.real (from universal_real)
-- ROW: -1 => std.standard.integer via implicit "-" [std.standard.integer] of std.standard.integer
-- ROW: 1 @12 => std.standard.integer (from universal_integer)
-- ROW: ia(0) + ia(1) => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: ia(0) => std.standard.integer index
-- ROW: 0 @9 => std.standard.integer (from universal_integer)
-- ROW: ia(1) => std.standard.integer index
-- ROW: 1 @13 => std.standard.integer (from universal_integer)
-- ROW: "x" & integer'image(i) & " " & real'image(re) & time'image(5 ns) => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: "x" & integer'image(i) & " " & real'image(re) => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: "x" & integer'image(i) & " " => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: "x" & integer'image(i) => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(i) => std.standard.string attribute image
-- ROW: real'image(re) => std.standard.string attribute image
-- ROW: time'image(5 ns) => std.standard.string attribute image
-- ROW: "i=" & to_string(i) => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: to_string(i) => std.standard.string via implicit to_string [std.standard.integer] of std.standard.integer
-- ROW: i > 0 => std.standard.boolean via implicit ">" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 0 @10 => std.standard.integer (from universal_integer)
-- ROW: note => std.standard.severity_level via std.standard.note
entity a2 is end;
architecture t of a2 is
  type color is (red, green, blue);
  type light is (red, amber, green);
  type rec is record x : integer; c : color; end record;
  type rec_ptr is access rec;
  type rec_arr is array (0 to 3) of rec;
  type ch2 is ('a', 'b', 'x');
  type ch2_vec is array (natural range <>) of ch2;
  type int_arr is array (0 to 3) of integer;
  type real_arr is array (0 to 3) of real;
  subtype word is bit_vector(7 downto 0);
  function g return integer is begin return 1; end;
  function g return real is begin return 1.0; end;
  function h(a : integer; b : integer := 2) return integer is begin return a + b; end;
  function "+"(l : color; r : integer) return color is begin return color'val(color'pos(l) + r); end;
  function "and"(l, r : integer) return integer is begin return l; end;
  procedure p(x : integer) is begin end;
  procedure p(x : color) is begin end;
  alias gg is g [return integer];
  function cnt return natural is begin return 0; end;
  signal sc : color;
  signal sv : ch2_vec(0 to 2) := "abx";
  constant c1 : light := red;
  constant c2 : color := red;
  constant ia : int_arr := (1, 2, 3, 4);
  constant ra : real_arr := real_arr(ia);
  constant w : word := x"AB";
  constant w2 : word := word'(x"AB");
  constant w3 : bit_vector := 8x"0F";
  constant w4 : bit := '1';
begin
  process
    variable r : rec;
    variable rp : rec_ptr;
    variable ra2 : rec_arr;
    variable i : integer;
    variable re : real;
    variable cc : character;
    variable b : boolean;
  begin
    i := g;
    re := g;
    i := gg;
    i := h(1);
    i := h(b => 3, a => 1);
    i := h(a => 1);
    i := cnt;
    i := cnt + 1;
    sc <= red;
    sc <= sc + 1;
    p(red);
    p(3);
    p(x => green);
    i := 3 and 4;
    b := true and false;
    rp := new rec;
    rp := new rec'(x => 1, c => red);
    rp.all.x := 1;
    rp.x := 2;
    i := rp.all.x + rp.x;
    ra2(1).x := 3;
    i := ra2(1).x;
    r.c := blue;
    cc := 'a';
    b := sv(0) = 'a';
    b := sv = "abx";
    b := c1 = red;
    b := c2 /= blue;
    b := r = r;
    b := ra2 = ra2;
    b := rp = null;
    b := 1.0 < 2.0;
    b := 3 ns > 2 ns;
    b := w = x"AB";
    b := w(0) = '1';
    b := w4 = '1';
    i := character'pos(cc) ;
    cc := character'val(65);
    i := color'pos(red);
    i := light'pos(red);
    re := 1.0 / 3.0 + real(i);
    i := 5 / 2 * 3;
    re := 2.0 ** 3;
    re := 2.0 ** (-1);
    i := ia(0) + ia(1);
    report "x" & integer'image(i) & " " & real'image(re) & time'image(5 ns);
    report "i=" & to_string(i);
    assert i > 0 report "bad" severity note;
    wait for 1 ns;
    wait;
  end process;
end;

-- CASE: u1 universal expressions in typed contexts, ranges, generates and case choices
-- TOOLS: accept
-- ROW: 4 @1 => std.standard.integer (from universal_integer)
-- ROW: 8 @1 => std.standard.integer (from universal_integer)
-- ROW: 0 @1 => std.standard.integer (from universal_integer)
-- ROW: 7 @1 => std.standard.integer (from universal_integer)
-- ROW: -100 => universal_integer via implicit "-" [universal_integer] of universal_integer
-- ROW: -1.0 => universal_real via implicit "-" [universal_real] of universal_real
-- ROW: 7 @2 => std.standard.integer (from universal_integer)
-- ROW: 0 @2 => std.standard.integer (from universal_integer)
-- ROW: 0 @3 => std.standard.integer (from universal_integer)
-- ROW: 2 * 3 @1 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @1 => std.standard.integer (from universal_integer)
-- ROW: 3 @1 => std.standard.integer (from universal_integer)
-- ROW: n - 1 @1 => std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @1 => std.standard.integer (from universal_integer)
-- ROW: 0 @4 => std.standard.integer (from universal_integer)
-- ROW: 3 @2 => std.standard.integer (from universal_integer)
-- ROW: -4 @1 => std.standard.integer via implicit "-" [std.standard.integer] of std.standard.integer
-- ROW: 4 @2 => std.standard.integer (from universal_integer)
-- ROW: 1 + 2 * 3 - 4 / 2 => std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 + 2 * 3 @1 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @2 => std.standard.integer (from universal_integer)
-- ROW: 2 * 3 @2 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @2 => std.standard.integer (from universal_integer)
-- ROW: 3 @3 => std.standard.integer (from universal_integer)
-- ROW: 4 / 2 => std.standard.integer via implicit "/" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 4 @3 => std.standard.integer (from universal_integer)
-- ROW: 2 @3 => std.standard.integer (from universal_integer)
-- ROW: 1 + 2 * 3 @2 => work.u1(t).my_int via implicit "+" [work.u1(t).my_int, work.u1(t).my_int] of work.u1(t).my_int
-- ROW: 1 @3 => work.u1(t).my_int (from universal_integer)
-- ROW: 2 * 3 @3 => work.u1(t).my_int via implicit "*" [work.u1(t).my_int, work.u1(t).my_int] of work.u1(t).my_int
-- ROW: 2 @4 => work.u1(t).my_int (from universal_integer)
-- ROW: 3 @4 => work.u1(t).my_int (from universal_integer)
-- ROW: 0.5 * 0.5 + 0.25 => work.u1(t).my_real via implicit "+" [work.u1(t).my_real, work.u1(t).my_real] of work.u1(t).my_real
-- ROW: 0.5 * 0.5 => work.u1(t).my_real via implicit "*" [work.u1(t).my_real, work.u1(t).my_real] of work.u1(t).my_real
-- ROW: 0.5 @1 => work.u1(t).my_real (from universal_real)
-- ROW: 0.5 @2 => work.u1(t).my_real (from universal_real)
-- ROW: 0.25 @1 => work.u1(t).my_real (from universal_real)
-- ROW: 2 * 5 ns + 1 ns @1 => std.standard.time via implicit "+" [std.standard.time, std.standard.time] of std.standard.time
-- ROW: 2 * 5 ns @1 => std.standard.time via implicit "*" [std.standard.integer, std.standard.time] of std.standard.time
-- ROW: 2 @5 => std.standard.integer (from universal_integer)
-- ROW: (2 * 3) * 1 ns => std.standard.time via implicit "*" [std.standard.integer, std.standard.time] of std.standard.time
-- ROW: 2 * 3 @4 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @6 => std.standard.integer (from universal_integer)
-- ROW: 3 @5 => std.standard.integer (from universal_integer)
-- ROW: 2.0 ** (-2) => std.standard.real via implicit "**" [std.standard.real, std.standard.integer] of std.standard.real
-- ROW: 2.0 @1 => std.standard.real (from universal_real)
-- ROW: -2 => std.standard.integer via implicit "-" [std.standard.integer] of std.standard.integer
-- ROW: 2 @7 => std.standard.integer (from universal_integer)
-- ROW: real(sv'length) * 0.5 => std.standard.real via implicit "*" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: real(sv'length) => std.standard.real conversion
-- ROW: sv'length @1 => universal_integer attribute length
-- ROW: 0.5 @3 => std.standard.real (from universal_real)
-- ROW: 1 + 2 = 3 => std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- ROW: 1 + 2 @1 => universal_integer via implicit "+" [universal_integer, universal_integer] of universal_integer
-- ROW: 1.5 * 2.0 < 4.0 => std.standard.boolean via implicit "<" [universal_real, universal_real] of universal_real
-- ROW: 1.5 * 2.0 @1 => universal_real via implicit "*" [universal_real, universal_real] of universal_real
-- ROW: abs (-3) + 7 mod 3 + (-7) rem 3 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: abs (-3) + 7 mod 3 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: abs (-3) => std.standard.integer via implicit "abs" [std.standard.integer] of std.standard.integer
-- ROW: -3 => std.standard.integer via implicit "-" [std.standard.integer] of std.standard.integer
-- ROW: 3 @7 => std.standard.integer (from universal_integer)
-- ROW: 7 mod 3 => std.standard.integer via implicit "mod" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 7 @3 => std.standard.integer (from universal_integer)
-- ROW: 3 @8 => std.standard.integer (from universal_integer)
-- ROW: (-7) rem 3 => std.standard.integer via implicit "rem" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: -7 => std.standard.integer via implicit "-" [std.standard.integer] of std.standard.integer
-- ROW: 7 @4 => std.standard.integer (from universal_integer)
-- ROW: 3 @9 => std.standard.integer (from universal_integer)
-- ROW: -2 ** 2 => std.standard.integer via implicit "-" [std.standard.integer] of std.standard.integer
-- ROW: 2 ** 2 => std.standard.integer via implicit "**" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @9 => std.standard.integer (from universal_integer)
-- ROW: 2 @10 => std.standard.integer (from universal_integer)
-- ROW: a'length * 2 + 1 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: a'length * 2 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: a'length @1 => std.standard.integer (from universal_integer) attribute length
-- ROW: 2 @11 => std.standard.integer (from universal_integer)
-- ROW: 1 @5 => std.standard.integer (from universal_integer)
-- ROW: sv'length / 2 => std.standard.integer via implicit "/" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: sv'length @2 => std.standard.integer (from universal_integer) attribute length
-- ROW: 2 @12 => std.standard.integer (from universal_integer)
-- ROW: integer'image(1 + 2) @1 => std.standard.string attribute image
-- ROW: 1 + 2 @2 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @6 => std.standard.integer (from universal_integer)
-- ROW: 2 @13 => std.standard.integer (from universal_integer)
-- ROW: 10 ns / 1 ns + 1 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 10 ns / 1 ns => std.standard.integer (from universal_integer) via implicit "/" [std.standard.time, std.standard.time] of std.standard.time
-- ROW: 1 @7 => std.standard.integer (from universal_integer)
-- ROW: my_int(K) + 1 => work.u1(t).my_int via implicit "+" [work.u1(t).my_int, work.u1(t).my_int] of work.u1(t).my_int
-- ROW: my_int(K) => work.u1(t).my_int conversion
-- ROW: 1 @8 => work.u1(t).my_int (from universal_integer)
-- ROW: 0 @5 => std.standard.integer (from universal_integer)
-- ROW: n - 1 @2 => std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @9 => std.standard.integer (from universal_integer)
-- ROW: sv2(i) => ieee.std_logic_1164.std_ulogic index
-- ROW: '0' => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'0'
-- ROW: 0 @6 => std.standard.integer (from universal_integer)
-- ROW: 2 * 3 @5 => std.standard.integer (from universal_integer) via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 @14 => universal_integer
-- ROW: 3 @10 => universal_integer
-- ROW: sv(i) => ieee.std_logic_1164.std_ulogic index
-- ROW: '1' => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'1'
-- ROW: 7 @5 => std.standard.integer (from universal_integer)
-- ROW: 0 @7 => std.standard.integer (from universal_integer)
-- ROW: x + 1 * 2 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 * 2 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @10 => std.standard.integer (from universal_integer)
-- ROW: 2 @15 => std.standard.integer (from universal_integer)
-- ROW: ar(1 + 2) => std.standard.integer index
-- ROW: 1 + 2 @3 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @11 => std.standard.integer (from universal_integer)
-- ROW: 2 @16 => std.standard.integer (from universal_integer)
-- ROW: ar(2 * 3 - 1) + ar(x + 1) => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: ar(2 * 3 - 1) => std.standard.integer index
-- ROW: 2 * 3 - 1 => std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 * 3 @6 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @17 => std.standard.integer (from universal_integer)
-- ROW: 3 @11 => std.standard.integer (from universal_integer)
-- ROW: 1 @12 => std.standard.integer (from universal_integer)
-- ROW: ar(x + 1) => std.standard.integer index
-- ROW: x + 1 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @13 => std.standard.integer (from universal_integer)
-- ROW: to_unsigned(2 ** n - 1, w) => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std.to_unsigned[1]
-- ROW: 2 ** n - 1 => std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 ** n => std.standard.integer via implicit "**" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @18 => std.standard.integer (from universal_integer)
-- ROW: 1 @14 => std.standard.integer (from universal_integer)
-- ROW: to_unsigned(2 ** 4 - 1, 8) => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std.to_unsigned[1]
-- ROW: 2 ** 4 - 1 => std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 ** 4 => std.standard.integer via implicit "**" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @19 => std.standard.integer (from universal_integer)
-- ROW: 4 @4 => std.standard.integer (from universal_integer)
-- ROW: 1 @15 => std.standard.integer (from universal_integer)
-- ROW: 8 @2 => std.standard.integer (from universal_integer)
-- ROW: a + 1 => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std."+"[7]
-- ROW: 1 @16 => std.standard.integer (from universal_integer)
-- ROW: a + 2 * 3 => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std."+"[7]
-- ROW: 2 * 3 @7 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @20 => std.standard.integer (from universal_integer)
-- ROW: 3 @12 => std.standard.integer (from universal_integer)
-- ROW: a = 0 => std.standard.boolean via ieee.numeric_std."="[5]
-- ROW: 0 @8 => std.standard.integer (from universal_integer)
-- ROW: a = 2 * 3 => std.standard.boolean via ieee.numeric_std."="[5]
-- ROW: 2 * 3 @8 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @21 => std.standard.integer (from universal_integer)
-- ROW: 3 @13 => std.standard.integer (from universal_integer)
-- ROW: resize(a, 8) + 1 => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std."+"[7]
-- ROW: resize(a, 8) => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std.resize[2]
-- ROW: 8 @3 => std.standard.integer (from universal_integer)
-- ROW: 1 @17 => std.standard.integer (from universal_integer)
-- ROW: resize(a, 2 * 4) + (1 + 1) => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std."+"[7]
-- ROW: resize(a, 2 * 4) => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std.resize[2]
-- ROW: 2 * 4 @1 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @22 => std.standard.integer (from universal_integer)
-- ROW: 4 @5 => std.standard.integer (from universal_integer)
-- ROW: 1 + 1 @1 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @18 => std.standard.integer (from universal_integer)
-- ROW: 1 @19 => std.standard.integer (from universal_integer)
-- ROW: 0 @9 => std.standard.integer (from universal_integer)
-- ROW: n - 1 @3 => std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @20 => std.standard.integer (from universal_integer)
-- ROW: 1 @21 => std.standard.integer (from universal_integer)
-- ROW: 2 * 3 @9 => std.standard.integer (from universal_integer) via implicit "*" [universal_integer, universal_integer] of universal_integer
-- ROW: 2 @23 => universal_integer
-- ROW: 3 @14 => universal_integer
-- ROW: -1 @1 => std.standard.integer (from universal_integer) via implicit "-" [universal_integer] of universal_integer
-- ROW: 1 @22 => universal_integer
-- ROW: 1 @23 => std.standard.integer (from universal_integer)
-- ROW: 1 + 1 @2 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @24 => std.standard.integer (from universal_integer)
-- ROW: 1 @25 => std.standard.integer (from universal_integer)
-- ROW: 2 * 3 @10 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @24 => std.standard.integer (from universal_integer)
-- ROW: 3 @15 => std.standard.integer (from universal_integer)
-- ROW: 2 * 4 @2 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @25 => std.standard.integer (from universal_integer)
-- ROW: 4 @6 => std.standard.integer (from universal_integer)
-- ROW: 2.0 ** (-1) + 3.0 ** 2 => std.standard.real via implicit "+" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: 2.0 ** (-1) => std.standard.real via implicit "**" [std.standard.real, std.standard.integer] of std.standard.real
-- ROW: 2.0 @3 => std.standard.real (from universal_real)
-- ROW: -1 @2 => std.standard.integer via implicit "-" [std.standard.integer] of std.standard.integer
-- ROW: 1 @26 => std.standard.integer (from universal_integer)
-- ROW: 3.0 ** 2 => std.standard.real via implicit "**" [std.standard.real, std.standard.integer] of std.standard.real
-- ROW: 3.0 @1 => std.standard.real (from universal_real)
-- ROW: 2 @26 => std.standard.integer (from universal_integer)
-- ROW: real(x) * 0.5 + real(a'length) / 2.0 => std.standard.real via implicit "+" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: real(x) * 0.5 => std.standard.real via implicit "*" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: real(x) => std.standard.real conversion
-- ROW: 0.5 @4 => std.standard.real (from universal_real)
-- ROW: real(a'length) / 2.0 => std.standard.real via implicit "/" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: real(a'length) => std.standard.real conversion
-- ROW: a'length @2 => universal_integer attribute length
-- ROW: 2.0 @4 => std.standard.real (from universal_real)
-- ROW: 1.0 / 3.0 => std.standard.real via implicit "/" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: 1.0 @3 => std.standard.real (from universal_real)
-- ROW: 3.0 @2 => std.standard.real (from universal_real)
-- ROW: to_sfixed(1.5 * 2.0, sf) => ieee.fixed_pkg.unresolved_sfixed via ieee.fixed_pkg.to_sfixed[4]
-- ROW: 1.5 * 2.0 @2 => std.standard.real via implicit "*" [std.standard.real, std.standard.real] of std.standard.real
-- ROW: 1.5 @2 => std.standard.real (from universal_real)
-- ROW: 2.0 @5 => std.standard.real (from universal_real)
-- ROW: to_sfixed(-0.25, 3, -4) => ieee.fixed_pkg.unresolved_sfixed via ieee.fixed_pkg.to_sfixed[3]
-- ROW: -0.25 => std.standard.real via implicit "-" [std.standard.real] of std.standard.real
-- ROW: 0.25 @2 => std.standard.real (from universal_real)
-- ROW: 3 @16 => std.standard.integer (from universal_integer)
-- ROW: -4 @2 => std.standard.integer via implicit "-" [std.standard.integer] of std.standard.integer
-- ROW: 4 @7 => std.standard.integer (from universal_integer)
-- ROW: integer'image(1 + 2) & integer'image(x * 2) => std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- ROW: integer'image(1 + 2) @2 => std.standard.string attribute image
-- ROW: 1 + 2 @4 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @27 => std.standard.integer (from universal_integer)
-- ROW: 2 @27 => std.standard.integer (from universal_integer)
-- ROW: integer'image(x * 2) => std.standard.string attribute image
-- ROW: x * 2 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @28 => std.standard.integer (from universal_integer)
-- ROW: time'image(2 * 5 ns) => std.standard.string attribute image
-- ROW: 2 * 5 ns @2 => std.standard.time via implicit "*" [std.standard.integer, std.standard.time] of std.standard.time
-- ROW: 2 @29 => std.standard.integer (from universal_integer)
-- ROW: 2 * 5 ns + 1 ns @2 => std.standard.time via implicit "+" [std.standard.time, std.standard.time] of std.standard.time
-- ROW: 2 * 5 ns @3 => std.standard.time via implicit "*" [std.standard.integer, std.standard.time] of std.standard.time
-- ROW: 2 @30 => std.standard.integer (from universal_integer)
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.fixed_pkg.all;
entity u1 is
  generic (n : natural := 4; w : natural := 8);
end;
architecture t of u1 is
  type arr is array (0 to 7) of integer;
  type my_int is range -100 to 100;
  type my_real is range -1.0 to 1.0;
  signal a : unsigned(7 downto 0);
  signal sv : std_logic_vector(0 to 2 * 3);
  signal sv2 : std_logic_vector(n - 1 downto 0);
  signal ar : arr;
  signal sf : sfixed(3 downto -4);
  constant K : integer := 1 + 2 * 3 - 4 / 2;
  constant M : my_int := 1 + 2 * 3;
  constant MR : my_real := 0.5 * 0.5 + 0.25;
  constant T1 : time := 2 * 5 ns + 1 ns;
  constant T2 : time := (2 * 3) * 1 ns;
  constant RR : real := 2.0 ** (-2);
  constant R2 : real := real(sv'length) * 0.5;
  constant B1 : boolean := 1 + 2 = 3;
  constant B3 : boolean := 1.5 * 2.0 < 4.0;
  constant I1 : integer := abs (-3) + 7 mod 3 + (-7) rem 3;
  constant I2 : integer := -2 ** 2;
  constant I3 : integer := a'length * 2 + 1;
  constant I4 : integer := sv'length / 2;
  constant S1 : string := integer'image(1 + 2);
  constant T3 : integer := 10 ns / 1 ns + 1;
  constant MI : my_int := my_int(K) + 1;
begin
  g1: for i in 0 to n - 1 generate
    sv2(i) <= '0';
  end generate;
  g2: for i in 0 to 2 * 3 generate
    sv(i) <= '1';
  end generate;
  process
    variable x : integer;
    variable u : unsigned(7 downto 0);
    variable b : boolean;
    variable re : real;
  begin
    x := x + 1 * 2;
    x := ar(1 + 2);
    x := ar(2 * 3 - 1) + ar(x + 1);
    u := to_unsigned(2 ** n - 1, w);
    u := to_unsigned(2 ** 4 - 1, 8);
    u := a + 1;
    u := a + 2 * 3;
    b := a = 0;
    b := a = 2 * 3;
    u := resize(a, 8) + 1;
    u := resize(a, 2 * 4) + (1 + 1);
    for i in 0 to n - 1 loop x := i; end loop;
    for i in 1 to 2 * 3 loop x := i; end loop;
    for i in -1 to 1 loop x := i; end loop;
    case x is
      when 1 + 1 => null;
      when 2 * 3 to 2 * 4 => null;
      when others => null;
    end case;
    re := 2.0 ** (-1) + 3.0 ** 2;
    re := real(x) * 0.5 + real(a'length) / 2.0;
    re := 1.0 / 3.0;
    sf <= to_sfixed(1.5 * 2.0, sf);
    sf <= to_sfixed(-0.25, 3, -4);
    report integer'image(1 + 2) & integer'image(x * 2);
    report time'image(2 * 5 ns);
    wait for 2 * 5 ns + 1 ns;
    wait;
  end process;
end;

-- CASE: n1 named association, operators in function form and expanded names
-- TOOLS: accept
-- ROW: 7 @1 => std.standard.integer (from universal_integer)
-- ROW: 0 @1 => std.standard.integer (from universal_integer)
-- ROW: 7 @2 => std.standard.integer (from universal_integer)
-- ROW: 0 @2 => std.standard.integer (from universal_integer)
-- ROW: 7 @3 => std.standard.integer (from universal_integer)
-- ROW: 0 @3 => std.standard.integer (from universal_integer)
-- ROW: to_unsigned(ARG => 5, SIZE => 8) => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std.to_unsigned[1]
-- ROW: 5 @1 => std.standard.integer (from universal_integer)
-- ROW: 8 @1 => std.standard.integer (from universal_integer)
-- ROW: to_unsigned(5, SIZE => 8) => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std.to_unsigned[1]
-- ROW: 5 @2 => std.standard.integer (from universal_integer)
-- ROW: 8 @2 => std.standard.integer (from universal_integer)
-- ROW: resize(ARG => a, NEW_SIZE => 8) => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std.resize[2]
-- ROW: 8 @3 => std.standard.integer (from universal_integer)
-- ROW: "+"(a, b) => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std."+"[1]
-- ROW: ieee.numeric_std."+"(a, b) => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std."+"[1]
-- ROW: ieee.numeric_std.resize(a, 8) => ieee.numeric_std.unresolved_unsigned via ieee.numeric_std.resize[2]
-- ROW: 8 @4 => std.standard.integer (from universal_integer)
-- ROW: std.standard."+"(1, 2) => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @1 => std.standard.integer (from universal_integer)
-- ROW: 2 @1 => std.standard.integer (from universal_integer)
-- ROW: "+"(1, 2) => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @2 => std.standard.integer (from universal_integer)
-- ROW: 2 @2 => std.standard.integer (from universal_integer)
-- ROW: "="(a, b) => std.standard.boolean via ieee.numeric_std."="[1]
-- ROW: ieee.numeric_std."="(a, b) => std.standard.boolean via ieee.numeric_std."="[1]
-- ROW: std.standard."="(i, 2) => std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @3 => std.standard.integer (from universal_integer)
-- ROW: "and"(true, false) => std.standard.boolean via implicit "and" [std.standard.boolean, std.standard.boolean] of std.standard.boolean
-- ROW: true => std.standard.boolean via std.standard.true
-- ROW: false => std.standard.boolean via std.standard.false
-- ROW: "and"(sl, '1') => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164."and"[1]
-- ROW: '1' @1 => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'1'
-- ROW: ieee.std_logic_1164."and"(sl, '1') => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164."and"[1]
-- ROW: '1' @2 => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'1'
-- ROW: write(l, string'("0101")) => procedure via std.textio.write[8]
-- ROW: string'("0101") => std.standard.string qualified
-- ROW: write(l, ch) => procedure via std.textio.write[4]
-- ROW: write(l, character'('1')) => procedure via std.textio.write[4]
-- ROW: character'('1') => std.standard.character qualified
-- ROW: '1' @3 => std.standard.character via std.standard.'1'[2]
-- ROW: write(l, integer'image(i)) => procedure via std.textio.write[8]
-- ROW: integer'image(i) => std.standard.string attribute image
-- ROW: write(L => l, VALUE => i, JUSTIFIED => right, FIELD => 4) => procedure via std.textio.write[5]
-- ROW: right => std.textio.side via std.textio.right
-- ROW: 4 => std.standard.integer (from universal_integer)
-- ROW: read(l, i, ok) => procedure via std.textio.read[9]
-- ROW: read(l, sv, ok) => procedure via ieee.std_logic_1164.read[3]
-- ROW: hread(l, sv) => procedure via ieee.std_logic_1164.hread[2]
-- ROW: oread(l, sv, ok) => procedure via ieee.std_logic_1164.oread[1]
-- ROW: '0' => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'0'
-- ROW: 'L' => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'L'
-- ROW: '1' @4 => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'1'
-- ROW: 'H' => ieee.std_logic_1164.std_ulogic via ieee.std_logic_1164.'H'
-- ROW: to_integer(a) => std.standard.integer via ieee.numeric_std.to_integer[1]
-- ROW: 0 @4 => std.standard.integer (from universal_integer)
-- ROW: idle @1 => work.n1(t).state_t via work.n1(t).idle
-- ROW: run @1 => work.n1(t).state_t via work.n1(t).run
-- ROW: run @2 => work.n1(t).state_t via work.n1(t).run
-- ROW: stop => work.n1(t).state_t via work.n1(t).stop
-- ROW: idle @2 => work.n1(t).state_t via work.n1(t).idle
-- ROW: state_t'pos(st) => std.standard.integer (from universal_integer) attribute pos
-- ROW: state_t'val(i) => work.n1(t).state_t attribute val
-- ROW: state_t'rightof(idle) => work.n1(t).state_t attribute rightof
-- ROW: idle @3 => work.n1(t).state_t via work.n1(t).idle
-- ROW: state_t'image(st) => std.standard.string attribute image
-- ROW: st = idle or st > run => std.standard.boolean via implicit "or" [std.standard.boolean, std.standard.boolean] of std.standard.boolean
-- ROW: st = idle => std.standard.boolean via implicit "=" [work.n1(t).state_t, work.n1(t).state_t] of work.n1(t).state_t
-- ROW: idle @4 => work.n1(t).state_t via work.n1(t).idle
-- ROW: st > run => std.standard.boolean via implicit ">" [work.n1(t).state_t, work.n1(t).state_t] of work.n1(t).state_t
-- ROW: run @3 => work.n1(t).state_t via work.n1(t).run
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.textio.all;
entity n1 is end;
architecture t of n1 is
  signal a, b : unsigned(7 downto 0);
  signal sl : std_logic;
  type state_t is (idle, run, stop);
  signal st : state_t;
begin
  process
    variable u : unsigned(7 downto 0);
    variable i : integer;
    variable l : line;
    variable bo : boolean;
    variable ok : boolean;
    variable ch : character;
    variable sv : std_logic_vector(7 downto 0);
  begin
    u := to_unsigned(ARG => 5, SIZE => 8);
    u := to_unsigned(5, SIZE => 8);
    u := resize(ARG => a, NEW_SIZE => 8);
    u := "+"(a, b);
    u := ieee.numeric_std."+"(a, b);
    u := ieee.numeric_std.resize(a, 8);
    i := std.standard."+"(1, 2);
    i := "+"(1, 2);
    bo := "="(a, b);
    bo := ieee.numeric_std."="(a, b);
    bo := std.standard."="(i, 2);
    bo := "and"(true, false);
    sl <= "and"(sl, '1');
    sl <= ieee.std_logic_1164."and"(sl, '1');
    write(l, string'("0101"));
    write(l, ch);
    write(l, character'('1'));
    write(l, integer'image(i));
    write(L => l, VALUE => i, JUSTIFIED => right, FIELD => 4);
    read(l, i, ok);
    read(l, sv, ok);
    hread(l, sv);
    oread(l, sv, ok);
    case sl is
      when '0' | 'L' => null;
      when '1' | 'H' => null;
      when others => null;
    end case;
    case to_integer(a) is
      when 0 => null;
      when others => null;
    end case;
    case st is
      when idle => st <= run;
      when run | stop => st <= idle;
    end case;
    i := state_t'pos(st);
    st <= state_t'val(i);
    st <= state_t'rightof(idle);
    report state_t'image(st);
    bo := st = idle or st > run;
    wait;
  end process;
end;

-- CASE: g1 generic package instances and generic subprograms
-- TOOLS: accept
-- ROW: 3 @1 => std.standard.integer (from universal_integer)
-- ROW: -4 @1 => std.standard.integer via implicit "-" [std.standard.integer] of std.standard.integer
-- ROW: 4 @1 => std.standard.integer (from universal_integer)
-- ROW: 3 @2 => std.standard.integer (from universal_integer)
-- ROW: -4 @2 => std.standard.integer via implicit "-" [std.standard.integer] of std.standard.integer
-- ROW: 4 @2 => std.standard.integer (from universal_integer)
-- ROW: twice(3) + M => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: twice(3) => std.standard.integer via work.gpi.twice
-- ROW: resize(a * a, a) => work.my_fixed.unresolved_sfixed via work.my_fixed.resize[4]
-- ROW: a * a => work.my_fixed.unresolved_sfixed via work.my_fixed."*"[2]
-- ROW: to_ufixed(1.25, b) => work.my_fixed.unresolved_ufixed via work.my_fixed.to_ufixed[4]
-- ROW: 1.25 => std.standard.real (from universal_real)
-- ROW: l + r => work.g1(t).process#1.sum.e via work.g1(t).process#1.sum."+"
-- ROW: isum(1, 2) + twice(i) => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: isum(1, 2) => std.standard.integer via work.g1(t).process#1.isum
-- ROW: 1 @2 => std.standard.integer (from universal_integer)
-- ROW: 2 @2 => std.standard.integer (from universal_integer)
-- ROW: twice(i) => std.standard.integer via work.gpi.twice
-- ROW: N * 2 => std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 2 @1 => std.standard.integer (from universal_integer)
-- ROW: f(f(x)) => work.gp.t via work.gp.f
-- ROW: f(x) => work.gp.t via work.gp.f
-- ROW: x + 1 => std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- ROW: 1 @1 => std.standard.integer (from universal_integer)
library ieee;
use ieee.fixed_float_types.all;
package my_fixed is new ieee.fixed_generic_pkg
  generic map (fixed_round_style => fixed_truncate, fixed_overflow_style => fixed_wrap, fixed_guard_bits => 0, no_warning => true);

package gp is
  generic (type t; N : natural; function f (x : t) return t);
  function twice (x : t) return t;
  constant M : natural := N * 2;
end package;
package body gp is
  function twice (x : t) return t is begin return f(f(x)); end;
end package body;

package inc is
  function inc (x : integer) return integer;
end package;
package body inc is
  function inc (x : integer) return integer is begin return x + 1; end;
end package body;

use work.inc.all;
package gpi is new work.gp generic map (t => integer, N => 3, f => inc);

library ieee;
use ieee.std_logic_1164.all;
use work.my_fixed.all;
use work.gpi.all;
entity g1 is end;
architecture t of g1 is
  signal a : sfixed(3 downto -4);
  signal b : ufixed(3 downto -4);
  constant k : integer := twice(3) + M;
begin
  a <= resize(a * a, a);
  b <= to_ufixed(1.25, b);
  process
    function sum generic (type e; function "+"(l, r : e) return e is <>) parameter (l, r : e) return e is begin return l + r; end;
    function isum is new sum generic map (e => integer);
    variable i : integer;
  begin
    i := isum(1, 2) + twice(i);
    wait;
  end process;
end;
