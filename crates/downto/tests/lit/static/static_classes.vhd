-- The static class of each kind of primary. Literals, constants, aliases,
-- calls of implicit and IEEE operations, value and function attributes of
-- locally static prefixes, qualified expressions, conversions, parentheses,
-- aggregates, indexed and selected names are locally static when their
-- parts are (LRM 9.4.2 a to p). A literal of TIME, 'VALUE of TIME, a
-- subtype with bounds of type TIME, a generic, a deferred constant, a
-- generate parameter, a constant of a globally static subtype, a call of a
-- pure function or pure method, an attribute of a prefix whose subtype is
-- not locally static, as an unconstrained port, generic or constant, and
-- 'PATH_NAME are globally static (LRM 9.4.3). A qualified expression whose
-- type mark is not fully constrained has the class of its operand, a
-- deliberate deviation from LRM 9.4.2 i. Signals, variables,
-- parameters, constants of a subprogram with a value that is not static,
-- impure calls and signal attributes are not static. A generic of a
-- package that maps its own generics is not classified.
-- RUN: downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: generic g : global subtype local
-- CHECK-NEXT: 644..645 3 : local
-- CHECK-NEXT: generic lbl : unknown subtype unknown
-- CHECK-NEXT: 663..667 "ab" : local
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: type pair : subtype local
-- CHECK-NEXT: subtype idx : subtype local
-- CHECK-NEXT: 825..831 0 to 7 : local
-- CHECK-NEXT: 825..826 0 : local
-- CHECK-NEXT: 830..831 7 : local
-- CHECK-NEXT: type arr : subtype local
-- CHECK-NEXT: 854..857 idx : local
-- CHECK-NEXT: constant k : local subtype local
-- CHECK-NEXT: 897..898 4 : local
-- CHECK-NEXT: constant v4 : local subtype local
-- CHECK-NEXT: 923..936 (others => 1) : local
-- CHECK-NEXT: 934..935 1 : local
-- CHECK-NEXT: constant r : local subtype local
-- CHECK-NEXT: 961..977 (x => 1, y => 2) : local
-- CHECK-NEXT: 967..968 1 : local
-- CHECK-NEXT: 975..976 2 : local
-- CHECK-NEXT: constant gk : global subtype local
-- CHECK-NEXT: 1006..1011 g + 1 : global
-- CHECK-NEXT: 1006..1007 g : global
-- CHECK-NEXT: 1010..1011 1 : local
-- CHECK-NEXT: constant dk : global subtype local
-- CHECK-NEXT: 1040..1052 work.pk.late : global
-- CHECK-NEXT: alias ak : local subtype local
-- CHECK-NEXT: 1078..1079 k : local
-- CHECK-NEXT: alias ag : global subtype local
-- CHECK-NEXT: 1105..1107 gk : global
-- CHECK-NEXT: constant t : global subtype local
-- CHECK-NEXT: 1132..1136 5 ns : global
-- CHECK-NEXT: constant f : local subtype local
-- CHECK-NEXT: 1164..1190 to_unsigned(3, 4) = "0011" : local
-- CHECK-NEXT: 1164..1181 to_unsigned(3, 4) : local
-- CHECK-NEXT: 1176..1177 3 : local
-- CHECK-NEXT: 1179..1180 4 : local
-- CHECK-NEXT: 1184..1190 "0011" : local
-- CHECK-NEXT: constant c : local subtype local
-- CHECK-NEXT: 1221..1232 '1' and '0' : local
-- CHECK-NEXT: 1221..1224 '1' : local
-- CHECK-NEXT: 1229..1232 '0' : local
-- CHECK-NEXT: constant q : local subtype local
-- CHECK-NEXT: 1260..1271 integer'(k) : local
-- CHECK-NEXT: 1268..1271 (k) : local
-- CHECK-NEXT: 1269..1270 k : local
-- CHECK-NEXT: constant cv : local subtype local
-- CHECK-NEXT: 1300..1312 integer(2.5) : local
-- CHECK-NEXT: 1308..1311 2.5 : local
-- CHECK-NEXT: constant pr : local subtype local
-- CHECK-NEXT: 1341..1344 (k) : local
-- CHECK-NEXT: 1342..1343 k : local
-- CHECK-NEXT: constant ag2 : local subtype local
-- CHECK-NEXT: 1370..1396 (0 to 3 => k, others => 0) : local
-- CHECK-NEXT: 1371..1377 0 to 3 : local
-- CHECK-NEXT: 1371..1372 0 : local
-- CHECK-NEXT: 1376..1377 3 : local
-- CHECK-NEXT: 1381..1382 k : local
-- CHECK-NEXT: 1394..1395 0 : local
-- CHECK-NEXT: type ints : subtype none
-- CHECK-NEXT: constant rg : global subtype local
-- CHECK-NEXT: 1474..1490 (x => g, y => k) : global
-- CHECK-NEXT: 1480..1481 g : global
-- CHECK-NEXT: 1488..1489 k : local
-- CHECK-NEXT: constant ix : local subtype local
-- CHECK-NEXT: 1519..1524 v4(2) : local
-- CHECK-NEXT: 1519..1521 v4 : local
-- CHECK-NEXT: 1522..1523 2 : local
-- CHECK-NEXT: constant sl : local subtype local
-- CHECK-NEXT: 1553..1556 r.y : local
-- CHECK-NEXT: 1553..1554 r : local
-- CHECK-NEXT: constant hi : local subtype local
-- CHECK-NEXT: 1585..1593 idx'high : local
-- CHECK-NEXT: constant pos : local subtype local
-- CHECK-NEXT: 1623..1633 idx'pos(3) : local
-- CHECK-NEXT: 1631..1632 3 : local
-- CHECK-NEXT: constant tv : global subtype local
-- CHECK-NEXT: 1659..1677 time'value("1 ns") : global
-- CHECK-NEXT: 1670..1676 "1 ns" : local
-- CHECK-NEXT: constant nm : global subtype global
-- CHECK-NEXT: 1705..1716 e'path_name : global
-- CHECK-NEXT: constant sn : local subtype local
-- CHECK-NEXT: 1744..1757 k'simple_name : local
-- CHECK-NEXT: constant ti : global subtype global
-- CHECK-NEXT: 1785..1801 time'image(1 ns) : global
-- CHECK-NEXT: 1796..1800 1 ns : global
-- CHECK-NEXT: constant ts : global subtype local
-- CHECK-NEXT: 1830..1839 ti'length : global
-- CHECK-NEXT: 1830..1832 ti : global
-- CHECK-NEXT: constant ty : global subtype local
-- CHECK-NEXT: 1868..1874 ts + 1 : global
-- CHECK-NEXT: 1868..1870 ts : global
-- CHECK-NEXT: 1873..1874 1 : local
-- CHECK-NEXT: constant bv : local subtype local
-- CHECK-NEXT: 1906..1923 bit_vector'("10") : local
-- CHECK-NEXT: 1917..1923 ("10") : local
-- CHECK-NEXT: 1918..1922 "10" : local
-- CHECK-NEXT: constant bl : local subtype local
-- CHECK-NEXT: 1952..1961 bv'length : local
-- CHECK-NEXT: 1952..1954 bv : local
-- CHECK-NEXT: subtype st : subtype global
-- CHECK-NEXT: 1990..2002 0 ns to 1 ns : global
-- CHECK-NEXT: 1990..1994 0 ns : global
-- CHECK-NEXT: 1998..2002 1 ns : global
-- CHECK-NEXT: constant tsl : global subtype local
-- CHECK-NEXT: 2029..2035 st'low : global
-- CHECK-NEXT: constant tsr : global subtype local
-- CHECK-NEXT: 2065..2080 st'pos(st'high) : global
-- CHECK-NEXT: 2072..2079 st'high : global
-- CHECK-NEXT: constant gl : global subtype local
-- CHECK-NEXT: 2109..2119 lbl'length : global
-- CHECK-NEXT: 2109..2112 lbl : unknown
-- CHECK-NEXT: constant vl : global subtype local
-- CHECK-NEXT: 2148..2156 v'length : global
-- CHECK-NEXT: 2148..2149 v : none
-- CHECK-NEXT: constant mc : unknown subtype local
-- CHECK-NEXT: 2185..2198 work.mapped.c : unknown
-- CHECK-NEXT: constant nk : none subtype local
-- CHECK-NEXT: 2341..2342 n : none
-- CHECK-NEXT: constant lk : local subtype local
-- CHECK-NEXT: 2373..2374 2 : local
-- CHECK-NEXT: 2423..2424 n : none
-- CHECK-NEXT: 2504..2512 b'length : global
-- CHECK-NEXT: 2504..2505 b : none
-- CHECK-NEXT: 2630..2631 0 : local
-- CHECK-NEXT: constant pf : global subtype local
-- CHECK-NEXT: 2667..2676 pure_f(k) : global
-- CHECK-NEXT: 2674..2675 k : local
-- CHECK-NEXT: constant ag3 : global subtype global
-- CHECK-NEXT: 2703..2719 (pure_f(2) => 1) : global
-- CHECK-NEXT: 2704..2713 pure_f(2) : global
-- CHECK-NEXT: 2711..2712 2 : local
-- CHECK-NEXT: 2717..2718 1 : local
-- CHECK-NEXT: constant ifn : global subtype local
-- CHECK-NEXT: 2749..2754 imp_f : none
-- CHECK-NEXT: constant mg : global subtype local
-- CHECK-NEXT: 2783..2789 sv.get : global
-- CHECK-NEXT: 2783..2785 sv : none
-- CHECK-NEXT: constant mn : global subtype local
-- CHECK-NEXT: 2818..2831 sv.next_value : none
-- CHECK-NEXT: 2818..2820 sv : none
-- CHECK-NEXT: 2856..2862 0 to g : global
-- CHECK-NEXT: 2856..2857 0 : local
-- CHECK-NEXT: 2861..2862 g : global
-- CHECK-NEXT: constant gi : global subtype local
-- CHECK-NEXT: 2901..2906 i * 2 : global
-- CHECK-NEXT: 2901..2902 i : global
-- CHECK-NEXT: 2905..2906 2 : local
-- CHECK-NEXT: constant sub_k : local subtype local
-- CHECK-NEXT: 3000..3001 1 : local
-- CHECK-NEXT: 3015..3016 x : none
-- CHECK-NEXT: 3020..3025 s + x : none
-- CHECK-NEXT: 3020..3021 s : none
-- CHECK-NEXT: 3024..3025 x : none
-- CHECK-NEXT: 3031..3032 x : none
-- CHECK-NEXT: 3036..3041 sub_k : local
-- CHECK-NEXT: 3050..3057 p'event : none
-- CHECK-NEXT: 3050..3051 p : none
-- CHECK-NEXT: work.mapped package t.vhd
-- CHECK-NEXT: generic n : unknown subtype local
-- CHECK-NEXT: constant c : unknown subtype local
-- CHECK-NEXT: 529..530 n : unknown
-- CHECK-NEXT: work.pk package t.vhd
-- CHECK-NEXT: constant late : global subtype local
-- CHECK-NEXT: type counter : subtype none
-- CHECK-NEXT: work.pk package body t.vhd
-- CHECK-NEXT: constant late : local subtype local
-- CHECK-NEXT: 219..220 1 : local
-- CHECK-NEXT: type counter : subtype unknown
-- CHECK-NEXT: 313..314 1 : local
-- CHECK-NEXT: 397..398 2 : local
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package pk is
  constant late : integer;
  type counter is protected
    function get return integer;
    impure function next_value return integer;
  end protected;
end;
package body pk is
  constant late : integer := 1;
  type counter is protected body
    function get return integer is
    begin
      return 1;
    end;
    impure function next_value return integer is
    begin
      return 2;
    end;
  end protected body;
end;
package mapped is
  generic (n : integer);
  generic map (n => 3);
  constant c : integer := n;
end;
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
entity e is
  generic (g : integer := 3; lbl : string := "ab");
  port (p : in bit; v : in bit_vector);
end;
architecture a of e is
  type pair is record
    x, y : integer;
  end record;
  subtype idx is integer range 0 to 7;
  type arr is array (idx) of integer;
  constant k : integer := 4;
  constant v4 : arr := (others => 1);
  constant r : pair := (x => 1, y => 2);
  constant gk : integer := g + 1;
  constant dk : integer := work.pk.late;
  alias ak : integer is k;
  alias ag : integer is gk;
  constant t : time := 5 ns;
  constant f : boolean := to_unsigned(3, 4) = "0011";
  constant c : std_ulogic := '1' and '0';
  constant q : integer := integer'(k);
  constant cv : integer := integer(2.5);
  constant pr : integer := (k);
  constant ag2 : arr := (0 to 3 => k, others => 0);
  type ints is array (integer range <>) of integer;
  constant rg : pair := (x => g, y => k);
  constant ix : integer := v4(2);
  constant sl : integer := r.y;
  constant hi : integer := idx'high;
  constant pos : integer := idx'pos(3);
  constant tv : time := time'value("1 ns");
  constant nm : string := e'path_name;
  constant sn : string := k'simple_name;
  constant ti : string := time'image(1 ns);
  constant ts : integer := ti'length;
  constant ty : integer := ts + 1;
  constant bv : bit_vector := bit_vector'("10");
  constant bl : integer := bv'length;
  subtype st is time range 0 ns to 1 ns;
  constant tsl : time := st'low;
  constant tsr : integer := st'pos(st'high);
  constant gl : integer := lbl'length;
  constant vl : integer := v'length;
  constant mc : integer := work.mapped.c;
  signal s : integer;
  shared variable sv : work.pk.counter;
  function pure_f (n : integer) return integer is
    constant nk : integer := n;
    constant lk : integer := 2;
    variable len : integer;
  begin
    return n;
  end;
  function width (b : bit_vector) return integer is
  begin
    return b'length;
  end;
  alias pf2 is pure_f [integer return integer];
  impure function imp_f return integer is
  begin
    return 0;
  end;
  constant pf : integer := pure_f(k);
  constant ag3 : ints := (pure_f(2) => 1);
  constant ifn : integer := imp_f;
  constant mg : integer := sv.get;
  constant mn : integer := sv.next_value;
begin
  gen : for i in 0 to g generate
    constant gi : integer := i * 2;
  begin
  end generate;
  process
    variable x : integer;
    constant sub_k : integer := 1;
  begin
    x := s + x;
    x := sub_k;
    if p'event then
    end if;
    wait;
  end process;
end;
