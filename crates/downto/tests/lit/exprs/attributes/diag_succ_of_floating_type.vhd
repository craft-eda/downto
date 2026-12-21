-- The prefix of 'SUCC is a discrete or physical type (LRM 16.2.2); both
-- reference tools reject a floating type.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 34..44 0.0 to 8.0 : universal_real range
-- CHECK-NEXT: 34..37 0.0 : universal_real
-- CHECK-NEXT: 41..44 8.0 : universal_real
-- CHECK-NEXT: 69..83 gain'succ(1.0) : error
-- CHECK-NEXT: 69..78 gain'succ : error
-- CHECK-NEXT: 79..82 1.0 : universal_real
-- CHECK-NEXT: t.vhd:69..78: error[DT0330]: the prefix of 'succ must be a discrete or physical type or subtype, not floating type gain
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type gain is range 0.0 to 8.0;
  constant c : gain := gain'succ(1.0);
end;
