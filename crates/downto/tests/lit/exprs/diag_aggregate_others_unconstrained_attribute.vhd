-- An aggregate with others has no index range as the value of an
-- attribute whose subtype has no index constraint (LRM 9.3.3.3 h); both
-- reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: 75..90 (others => '1') : error
-- CHECK-NEXT: 86..89 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT: t.vhd:75..90: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  attribute pat : bit_vector;
  attribute pat of e : entity is (others => '1');
end;
