-- An aggregate with others has no index range as the actual of a formal
-- whose subtype has an index constraint but an element subtype without
-- one: the subtype is not fully constrained (LRM 9.3.3.3 a, 5.1). NVC
-- rejects it; GHDL accepts it, against the text.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 90..96 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 90..91 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 95..96 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: 146..152 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 146..147 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 151..152 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 198..219 q((others => "0000")) : procedure via work.p.q
-- CHECK-NEXT: 200..218 (others => "0000") : error
-- CHECK-NEXT: 211..217 "0000" : std.standard.bit_vector
-- CHECK-NEXT: t.vhd:200..218: error[DT0319]: the index range of an aggregate with others is not determined here: the subtype of mem here is not fully constrained
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type mem is array (natural range <>) of bit_vector;
  procedure q (v : mem(0 to 1));
end;
package body p is
  procedure q (v : mem(0 to 1)) is begin end;
  procedure t is
  begin
    q((others => "0000"));
  end;
end;
