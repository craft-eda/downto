-- An array aggregate with others enclosed in parentheses, at any depth, has
-- no index range where the aggregate itself would have none (LRM 9.3.3.3):
-- a generic or port default, an actual, a function result or an assigned
-- value of a subtype that is not fully constrained (a to e), an initial
-- value (f), an attribute value (h), the operand of a qualified expression
-- (i), the operand of a predefined operator, a case choice of a selector
-- whose subtype is not locally static (j) and a parenthesised subaggregate
-- (k). Each is DT0319, in the default mode as under --strict.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.ent entity t.vhd
-- CHECK-NEXT:   43..60 ((others => '0')) : std.standard.bit_vector
-- CHECK-NEXT:   44..59 (others => '0') : error
-- CHECK-NEXT:   55..58 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT:   92..109 ((others => '0')) : std.standard.bit_vector
-- CHECK-NEXT:   93..108 (others => '0') : error
-- CHECK-NEXT:   104..107 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: work.ent(rtl) architecture t.vhd
-- CHECK-NEXT: work.pk package t.vhd
-- CHECK-NEXT: work.pk package body t.vhd
-- CHECK-NEXT:   420..437 ((others => '0')) : std.standard.bit_vector
-- CHECK-NEXT:   421..436 (others => '0') : error
-- CHECK-NEXT:   432..435 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT:   506..507 v : std.standard.bit_vector
-- CHECK-NEXT:   511..530 (((others => '1'))) : std.standard.bit_vector
-- CHECK-NEXT:   512..529 ((others => '1')) : std.standard.bit_vector
-- CHECK-NEXT:   513..528 (others => '1') : error
-- CHECK-NEXT:   524..527 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT: work.top entity t.vhd
-- CHECK-NEXT: work.top(rtl) architecture t.vhd
-- CHECK-NEXT:   633..650 ((others => 'a')) : std.standard.string
-- CHECK-NEXT:   634..649 (others => 'a') : error
-- CHECK-NEXT:   645..648 'a' : std.standard.character via std.standard.'a'
-- CHECK-NEXT:   678..702 string'((others => 'a')) : std.standard.string qualified
-- CHECK-NEXT:   685..702 ((others => 'a')) : std.standard.string
-- CHECK-NEXT:   686..701 (others => 'a') : error
-- CHECK-NEXT:   697..700 'a' : std.standard.character via std.standard.'a'
-- CHECK-NEXT:   730..756 string'(((others => 'a'))) : std.standard.string qualified
-- CHECK-NEXT:   737..756 (((others => 'a'))) : std.standard.string
-- CHECK-NEXT:   738..755 ((others => 'a')) : std.standard.string
-- CHECK-NEXT:   739..754 (others => 'a') : error
-- CHECK-NEXT:   750..753 'a' : std.standard.character via std.standard.'a'
-- CHECK-NEXT:   788..816 ((others => '0')) and "1111" : std.standard.bit_vector via implicit "and" [std.standard.bit_vector, std.standard.bit_vector] of std.standard.bit_vector
-- CHECK-NEXT:   788..805 ((others => '0')) : std.standard.bit_vector
-- CHECK-NEXT:   789..804 (others => '0') : error
-- CHECK-NEXT:   800..803 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT:   810..816 "1111" : std.standard.bit_vector
-- CHECK-NEXT:   848..868 f(((others => '0'))) : std.standard.bit_vector via work.pk.f
-- CHECK-NEXT:   850..867 ((others => '0')) : std.standard.bit_vector
-- CHECK-NEXT:   851..866 (others => '0') : error
-- CHECK-NEXT:   862..865 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT:   956..983 (((others => '0')), "1111") : work.top(rtl).um
-- CHECK-NEXT:   957..974 ((others => '0')) : work.top(rtl).um subaggregate
-- CHECK-NEXT:   958..973 (others => '0') : error
-- CHECK-NEXT:   969..972 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT:   976..982 "1111" : work.top(rtl).um subaggregate
-- CHECK-NEXT:   1026..1043 ((others => 'x')) : std.standard.string
-- CHECK-NEXT:   1027..1042 (others => 'x') : error
-- CHECK-NEXT:   1038..1041 'x' : std.standard.character via std.standard.'x'
-- CHECK-NEXT:   1069..1075 0 to 3 : std.standard.integer range
-- CHECK-NEXT:   1069..1070 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   1074..1075 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   1124..1141 ((others => '1')) : std.standard.bit_vector
-- CHECK-NEXT:   1125..1140 (others => '1') : error
-- CHECK-NEXT:   1136..1139 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT:   1158..1175 ((others => '1')) : std.standard.bit_vector
-- CHECK-NEXT:   1159..1174 (others => '1') : error
-- CHECK-NEXT:   1170..1173 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT:   1215..1238 new bit_vector'("0000") : work.pk.bv_ptr
-- CHECK-NEXT:   1219..1238 bit_vector'("0000") : std.standard.bit_vector qualified
-- CHECK-NEXT:   1230..1238 ("0000") : std.standard.bit_vector
-- CHECK-NEXT:   1231..1237 "0000" : std.standard.bit_vector
-- CHECK-NEXT:   1257..1262 p.all : std.standard.bit_vector dereference
-- CHECK-NEXT:   1257..1258 p : work.pk.bv_ptr
-- CHECK-NEXT:   1277..1294 ((others => '0')) : std.standard.bit_vector
-- CHECK-NEXT:   1278..1293 (others => '0') : error
-- CHECK-NEXT:   1289..1292 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: t.vhd:44..59: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:93..108: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:421..436: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:513..528: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:634..649: error[DT0319]: the index range of an aggregate with others is not determined here: string has no index constraint
-- CHECK-NEXT: t.vhd:686..701: error[DT0319]: the index range of an aggregate with others is not determined here: string has no index constraint
-- CHECK-NEXT: t.vhd:739..754: error[DT0319]: the index range of an aggregate with others is not determined here: string has no index constraint
-- CHECK-NEXT: t.vhd:789..804: error[DT0319]: the index range of an aggregate with others is not determined here: the parameters of the predefined "and" have the base type of bit_vector, which has no index constraint
-- CHECK-NEXT: t.vhd:851..866: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:958..973: error[DT0319]: the index range of an aggregate with others is not determined here: um has no index constraint
-- CHECK-NEXT: t.vhd:1027..1042: error[DT0319]: the index range of an aggregate with others is not determined here: string has no index constraint
-- CHECK-NEXT: t.vhd:1125..1140: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:1159..1174: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:1278..1293: error[DT0319]: the index range of an aggregate with others is not determined here: the object a dereference designates takes its index range from its allocator: bit_vector has no index constraint
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity ent is
  generic (g : bit_vector := ((others => '0')));
  port (p : in bit_vector := ((others => '0')));
end;
architecture rtl of ent is begin end;
package pk is
  type bv_ptr is access bit_vector;
  attribute att : string;
  function f (x : bit_vector) return bit_vector;
  procedure pr (variable v : out bit_vector);
end;
package body pk is
  function f (x : bit_vector) return bit_vector is
  begin
    return ((others => '0'));
  end;
  procedure pr (variable v : out bit_vector) is
  begin
    v := (((others => '1')));
  end;
end;
use work.pk.all;
entity top is end;
architecture rtl of top is
  constant c1 : string := ((others => 'a'));
  constant c2 : string := string'((others => 'a'));
  constant c3 : string := string'(((others => 'a')));
  constant c4 : bit_vector := ((others => '0')) and "1111";
  constant c5 : bit_vector := f(((others => '0')));
  type um is array (natural range <>, natural range <>) of bit;
  constant c6 : um := (((others => '0')), "1111");
  attribute att of rtl : architecture is ((others => 'x'));
  signal s : bit_vector(0 to 3);
begin
  u : entity work.ent generic map (g => ((others => '1'))) port map (p => ((others => '1')));
  process
    variable p : bv_ptr := new bit_vector'("0000");
  begin
    case p.all is
      when ((others => '0')) => null;
      when others => null;
    end case;
    wait;
  end process;
end;
