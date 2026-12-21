-- The only TO_STRING that STANDARD declares for an array type here is the
-- one of BIT_VECTOR (LRM 5.3.2.4), whose parameter has no index constraint,
-- so the call resolves and the aggregate with others has no index range as
-- its actual (LRM 9.3.3.3 a); both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: 113..139 to_string((others => '1')) : std.standard.string via implicit to_string [std.standard.bit_vector] of std.standard.bit_vector
-- CHECK-NEXT: 123..138 (others => '1') : error
-- CHECK-NEXT: 134..137 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT: t.vhd:123..138: error[DT0319]: the index range of an aggregate with others is not determined here: the parameters of the predefined to_string have the base type of bit_vector, which has no index constraint
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  function f return string;
end;
package body p is
  function f return string is
  begin
    return to_string((others => '1'));
  end;
end;
