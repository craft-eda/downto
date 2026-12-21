-- The prefix of 'EVENT is a signal (LRM 16.2.4); both reference tools
-- reject a type.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 39..48 bit'event : error
-- CHECK-NEXT: t.vhd:39..48: error[DT0330]: the prefix of 'event must denote a signal, not a type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant c : boolean := bit'event;
end;
