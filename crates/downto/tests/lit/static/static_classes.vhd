-- The static class of each kind of primary. Literals, constants, aliases,
-- calls of implicit and IEEE operations, value and function attributes,
-- qualified expressions, conversions, parentheses, aggregates, indexed and
-- selected names are locally static when their parts are (LRM 9.4.2 a to
-- p). A literal of TIME, 'VALUE of TIME, a generic, a deferred constant, a
-- generate parameter, a constant of a globally static subtype, a call of a
-- pure function and 'PATH_NAME are globally static (LRM 9.4.3). Signals,
-- variables, parameters, impure calls and signal attributes are not
-- static.
-- RUN: downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: generic g : global subtype local
-- CHECK-NEXT: 153..154 3 : local
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: type pair : subtype local
-- CHECK-NEXT: subtype idx : subtype local
-- CHECK-NEXT: 293..299 0 to 7 : local
-- CHECK-NEXT: 293..294 0 : local
-- CHECK-NEXT: 298..299 7 : local
-- CHECK-NEXT: type arr : subtype local
-- CHECK-NEXT: 322..325 idx : local
-- CHECK-NEXT: constant k : local subtype local
-- CHECK-NEXT: 365..366 4 : local
-- CHECK-NEXT: constant v : local subtype local
-- CHECK-NEXT: 390..403 (others => 1) : local
-- CHECK-NEXT: 401..402 1 : local
-- CHECK-NEXT: constant r : local subtype local
-- CHECK-NEXT: 428..444 (x => 1, y => 2) : local
-- CHECK-NEXT: 434..435 1 : local
-- CHECK-NEXT: 442..443 2 : local
-- CHECK-NEXT: constant gk : global subtype local
-- CHECK-NEXT: 473..478 g + 1 : global
-- CHECK-NEXT: 473..474 g : global
-- CHECK-NEXT: 477..478 1 : local
-- CHECK-NEXT: constant dk : global subtype local
-- CHECK-NEXT: 507..519 work.pk.late : global
-- CHECK-NEXT: alias ak : local subtype local
-- CHECK-NEXT: 545..546 k : local
-- CHECK-NEXT: alias ag : global subtype local
-- CHECK-NEXT: 572..574 gk : global
-- CHECK-NEXT: constant t : global subtype local
-- CHECK-NEXT: 599..603 5 ns : global
-- CHECK-NEXT: constant f : local subtype local
-- CHECK-NEXT: 631..657 to_unsigned(3, 4) = "0011" : local
-- CHECK-NEXT: 631..648 to_unsigned(3, 4) : local
-- CHECK-NEXT: 643..644 3 : local
-- CHECK-NEXT: 646..647 4 : local
-- CHECK-NEXT: 651..657 "0011" : local
-- CHECK-NEXT: constant c : local subtype local
-- CHECK-NEXT: 688..699 '1' and '0' : local
-- CHECK-NEXT: 688..691 '1' : local
-- CHECK-NEXT: 696..699 '0' : local
-- CHECK-NEXT: constant q : local subtype local
-- CHECK-NEXT: 727..738 integer'(k) : local
-- CHECK-NEXT: 735..738 (k) : local
-- CHECK-NEXT: 736..737 k : local
-- CHECK-NEXT: constant cv : local subtype local
-- CHECK-NEXT: 767..779 integer(2.5) : local
-- CHECK-NEXT: 775..778 2.5 : local
-- CHECK-NEXT: constant pr : local subtype local
-- CHECK-NEXT: 808..811 (k) : local
-- CHECK-NEXT: 809..810 k : local
-- CHECK-NEXT: constant ag2 : local subtype local
-- CHECK-NEXT: 837..863 (0 to 3 => k, others => 0) : local
-- CHECK-NEXT: 838..844 0 to 3 : local
-- CHECK-NEXT: 838..839 0 : local
-- CHECK-NEXT: 843..844 3 : local
-- CHECK-NEXT: 848..849 k : local
-- CHECK-NEXT: 861..862 0 : local
-- CHECK-NEXT: constant rg : global subtype local
-- CHECK-NEXT: 889..905 (x => g, y => k) : global
-- CHECK-NEXT: 895..896 g : global
-- CHECK-NEXT: 903..904 k : local
-- CHECK-NEXT: constant ix : local subtype local
-- CHECK-NEXT: 934..938 v(2) : local
-- CHECK-NEXT: 934..935 v : local
-- CHECK-NEXT: 936..937 2 : local
-- CHECK-NEXT: constant sl : local subtype local
-- CHECK-NEXT: 967..970 r.y : local
-- CHECK-NEXT: 967..968 r : local
-- CHECK-NEXT: constant hi : local subtype local
-- CHECK-NEXT: 999..1007 idx'high : local
-- CHECK-NEXT: constant pos : local subtype local
-- CHECK-NEXT: 1037..1047 idx'pos(3) : local
-- CHECK-NEXT: 1045..1046 3 : local
-- CHECK-NEXT: constant tv : global subtype local
-- CHECK-NEXT: 1073..1091 time'value("1 ns") : global
-- CHECK-NEXT: 1084..1090 "1 ns" : local
-- CHECK-NEXT: constant nm : global subtype local
-- CHECK-NEXT: 1119..1130 e'path_name : global
-- CHECK-NEXT: 1223..1224 n : none
-- CHECK-NEXT: 1294..1295 0 : local
-- CHECK-NEXT: constant pf : global subtype local
-- CHECK-NEXT: 1331..1340 pure_f(k) : global
-- CHECK-NEXT: 1338..1339 k : local
-- CHECK-NEXT: constant ifn : global subtype local
-- CHECK-NEXT: 1370..1375 imp_f : none
-- CHECK-NEXT: 1400..1406 0 to g : global
-- CHECK-NEXT: 1400..1401 0 : local
-- CHECK-NEXT: 1405..1406 g : global
-- CHECK-NEXT: constant gi : global subtype local
-- CHECK-NEXT: 1445..1450 i * 2 : global
-- CHECK-NEXT: 1445..1446 i : global
-- CHECK-NEXT: 1449..1450 2 : local
-- CHECK-NEXT: constant sub_k : local subtype local
-- CHECK-NEXT: 1544..1545 1 : local
-- CHECK-NEXT: 1559..1560 x : none
-- CHECK-NEXT: 1564..1569 s + x : none
-- CHECK-NEXT: 1564..1565 s : none
-- CHECK-NEXT: 1568..1569 x : none
-- CHECK-NEXT: 1575..1576 x : none
-- CHECK-NEXT: 1580..1585 sub_k : local
-- CHECK-NEXT: 1594..1601 p'event : none
-- CHECK-NEXT: 1594..1595 p : none
-- CHECK-NEXT: work.pk package t.vhd
-- CHECK-NEXT: constant late : global subtype local
-- CHECK-NEXT: work.pk package body t.vhd
-- CHECK-NEXT: constant late : local subtype local
-- CHECK-NEXT: 1697..1698 1 : local
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package pk is
  constant late : integer;
end;
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
entity e is
  generic (g : integer := 3);
  port (p : in bit);
end;
architecture a of e is
  type pair is record
    x, y : integer;
  end record;
  subtype idx is integer range 0 to 7;
  type arr is array (idx) of integer;
  constant k : integer := 4;
  constant v : arr := (others => 1);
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
  constant rg : pair := (x => g, y => k);
  constant ix : integer := v(2);
  constant sl : integer := r.y;
  constant hi : integer := idx'high;
  constant pos : integer := idx'pos(3);
  constant tv : time := time'value("1 ns");
  constant nm : string := e'path_name;
  signal s : integer;
  function pure_f (n : integer) return integer is
  begin
    return n;
  end;
  impure function imp_f return integer is
  begin
    return 0;
  end;
  constant pf : integer := pure_f(k);
  constant ifn : integer := imp_f;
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
package body pk is
  constant late : integer := 1;
end;
