-- 'Z' is not a literal of BIT (LRM 5.2.2.1); both reference tools reject
-- it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 35..38 'Z' : error
-- CHECK-NEXT: t.vhd:35..38: error[DT0318]: 'Z' is not a literal of type bit
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant b : bit := 'Z';
end;
