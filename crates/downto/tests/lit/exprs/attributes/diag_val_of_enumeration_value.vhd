-- The parameter of 'VAL is of an integer type (LRM 16.2.2); both
-- reference tools reject an enumeration value.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 67..83 color'val(green) : error
-- CHECK-NEXT: 67..76 color'val : error
-- CHECK-NEXT: 77..82 green : work.p.color via work.p.green
-- CHECK-NEXT: t.vhd:67..76: error[DT0330]: the parameter of 'val must be of an integer type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type color is (red, green);
  constant c : color := color'val(green);
end;
