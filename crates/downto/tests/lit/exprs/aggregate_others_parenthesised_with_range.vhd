-- The twins of the parenthesised aggregates with others that have no index
-- range: in places whose subtype is fully constrained, the default mode
-- accepts each (LRM 9.3.3.3; the deviations DT0906 and DT0909 under
-- --strict).
-- RUN: downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.ent entity t.vhd
-- CHECK-NEXT:   40..46 0 to 3 : std.standard.integer range
-- CHECK-NEXT:   40..41 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   45..46 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   51..68 ((others => '0')) : std.standard.bit_vector
-- CHECK-NEXT:   52..67 (others => '0') : std.standard.bit_vector
-- CHECK-NEXT:   63..66 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT:   97..103 0 to 3 : std.standard.integer range
-- CHECK-NEXT:   97..98 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   102..103 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   108..125 ((others => '0')) : std.standard.bit_vector
-- CHECK-NEXT:   109..124 (others => '0') : std.standard.bit_vector
-- CHECK-NEXT:   120..123 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: work.ent(rtl) architecture t.vhd
-- CHECK-NEXT: work.pk package t.vhd
-- CHECK-NEXT:   213..219 0 to 3 : std.standard.integer range
-- CHECK-NEXT:   213..214 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   218..219 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   274..280 1 to 2 : std.standard.integer range
-- CHECK-NEXT:   274..275 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   279..280 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: work.pk package body t.vhd
-- CHECK-NEXT:   459..476 ((others => '0')) : std.standard.bit_vector
-- CHECK-NEXT:   460..475 (others => '0') : std.standard.bit_vector
-- CHECK-NEXT:   471..474 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT:   538..539 v : std.standard.bit_vector
-- CHECK-NEXT:   543..562 (((others => '1'))) : std.standard.bit_vector
-- CHECK-NEXT:   544..561 ((others => '1')) : std.standard.bit_vector
-- CHECK-NEXT:   545..560 (others => '1') : std.standard.bit_vector
-- CHECK-NEXT:   556..559 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT: work.top entity t.vhd
-- CHECK-NEXT: work.top(rtl) architecture t.vhd
-- CHECK-NEXT:   662..668 1 to 2 : std.standard.integer range
-- CHECK-NEXT:   662..663 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   667..668 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   673..690 ((others => 'a')) : std.standard.string
-- CHECK-NEXT:   674..689 (others => 'a') : std.standard.string
-- CHECK-NEXT:   685..688 'a' : std.standard.character via std.standard.'a'
-- CHECK-NEXT:   714..734 s2'((others => 'a')) : std.standard.string qualified
-- CHECK-NEXT:   717..734 ((others => 'a')) : std.standard.string
-- CHECK-NEXT:   718..733 (others => 'a') : std.standard.string
-- CHECK-NEXT:   729..732 'a' : std.standard.character via std.standard.'a'
-- CHECK-NEXT:   759..782 bv4'(((others => '1'))) : std.standard.bit_vector qualified
-- CHECK-NEXT:   763..782 (((others => '1'))) : std.standard.bit_vector
-- CHECK-NEXT:   764..781 ((others => '1')) : std.standard.bit_vector
-- CHECK-NEXT:   765..780 (others => '1') : std.standard.bit_vector
-- CHECK-NEXT:   776..779 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT:   814..846 bv4'((others => '0')) and "1111" : std.standard.bit_vector via implicit "and" [std.standard.bit_vector, std.standard.bit_vector] of std.standard.bit_vector
-- CHECK-NEXT:   814..835 bv4'((others => '0')) : std.standard.bit_vector qualified
-- CHECK-NEXT:   818..835 ((others => '0')) : std.standard.bit_vector
-- CHECK-NEXT:   819..834 (others => '0') : std.standard.bit_vector
-- CHECK-NEXT:   830..833 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT:   840..846 "1111" : std.standard.bit_vector
-- CHECK-NEXT:   878..898 f(((others => '0'))) : std.standard.bit_vector via work.pk.f
-- CHECK-NEXT:   880..897 ((others => '0')) : std.standard.bit_vector
-- CHECK-NEXT:   881..896 (others => '0') : std.standard.bit_vector
-- CHECK-NEXT:   892..895 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT:   983..989 0 to 1 : std.standard.integer range
-- CHECK-NEXT:   983..984 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   988..989 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   991..997 0 to 3 : std.standard.integer range
-- CHECK-NEXT:   991..992 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   996..997 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   1002..1029 (((others => '0')), "1111") : work.top(rtl).um
-- CHECK-NEXT:   1003..1020 ((others => '0')) : work.top(rtl).um subaggregate
-- CHECK-NEXT:   1004..1019 (others => '0') : work.top(rtl).um subaggregate
-- CHECK-NEXT:   1015..1018 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT:   1022..1028 "1111" : work.top(rtl).um subaggregate
-- CHECK-NEXT:   1072..1089 ((others => 'x')) : std.standard.string
-- CHECK-NEXT:   1073..1088 (others => 'x') : std.standard.string
-- CHECK-NEXT:   1084..1087 'x' : std.standard.character via std.standard.'x'
-- CHECK-NEXT:   1115..1121 0 to 3 : std.standard.integer range
-- CHECK-NEXT:   1115..1116 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   1120..1121 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   1170..1187 ((others => '1')) : std.standard.bit_vector
-- CHECK-NEXT:   1171..1186 (others => '1') : std.standard.bit_vector
-- CHECK-NEXT:   1182..1185 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT:   1204..1221 ((others => '1')) : std.standard.bit_vector
-- CHECK-NEXT:   1205..1220 (others => '1') : std.standard.bit_vector
-- CHECK-NEXT:   1216..1219 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT:   1261..1277 new bv4'("0000") : work.pk.bv_ptr
-- CHECK-NEXT:   1265..1277 bv4'("0000") : std.standard.bit_vector qualified
-- CHECK-NEXT:   1269..1277 ("0000") : std.standard.bit_vector
-- CHECK-NEXT:   1270..1276 "0000" : std.standard.bit_vector
-- CHECK-NEXT:   1296..1301 p.all : std.standard.bit_vector dereference
-- CHECK-NEXT:   1296..1297 p : work.pk.bv_ptr
-- CHECK-NEXT:   1316..1333 ((others => '0')) : std.standard.bit_vector
-- CHECK-NEXT:   1317..1332 (others => '0') : std.standard.bit_vector
-- CHECK-NEXT:   1328..1331 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity ent is
  generic (g : bit_vector(0 to 3) := ((others => '0')));
  port (p : in bit_vector(0 to 3) := ((others => '0')));
end;
architecture rtl of ent is begin end;
package pk is
  subtype bv4 is bit_vector(0 to 3);
  type bv_ptr is access bv4;
  subtype s2 is string(1 to 2);
  attribute att : s2;
  function f (x : bv4) return bv4;
  procedure pr (variable v : out bv4);
end;
package body pk is
  function f (x : bv4) return bv4 is
  begin
    return ((others => '0'));
  end;
  procedure pr (variable v : out bv4) is
  begin
    v := (((others => '1')));
  end;
end;
use work.pk.all;
entity top is end;
architecture rtl of top is
  constant c1 : string(1 to 2) := ((others => 'a'));
  constant c2 : s2 := s2'((others => 'a'));
  constant c3 : bv4 := bv4'(((others => '1')));
  constant c4 : bit_vector := bv4'((others => '0')) and "1111";
  constant c5 : bit_vector := f(((others => '0')));
  type um is array (natural range <>, natural range <>) of bit;
  constant c6 : um(0 to 1, 0 to 3) := (((others => '0')), "1111");
  attribute att of rtl : architecture is ((others => 'x'));
  signal s : bit_vector(0 to 3);
begin
  u : entity work.ent generic map (g => ((others => '1'))) port map (p => ((others => '1')));
  process
    variable p : bv_ptr := new bv4'("0000");
  begin
    case p.all is
      when ((others => '0')) => null;
      when others => null;
    end case;
    wait;
  end process;
end;
