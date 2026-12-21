-- A predefined operator is declared for the type, and the base type of a
-- constrained array type has no index constraint (LRM 5.1, 5.3.2.1), so an
-- aggregate with others has no index range as an operand (LRM 9.3.3.3 a);
-- both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 35..41 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 35..36 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 40..41 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: 175..194 v = (others => '0') : std.standard.boolean via implicit "=" [work.p.word, work.p.word] of work.p.word
-- CHECK-NEXT: 175..176 v : work.p.word
-- CHECK-NEXT: 179..194 (others => '0') : error
-- CHECK-NEXT: 190..193 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: t.vhd:179..194: error[DT0319]: the index range of an aggregate with others is not determined here: the parameters of the predefined operator "=" have the base type of word, which has no index constraint
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type word is array (0 to 3) of bit;
  function f (v : word) return boolean;
end;
package body p is
  function f (v : word) return boolean is
  begin
    return v = (others => '0');
  end;
end;
