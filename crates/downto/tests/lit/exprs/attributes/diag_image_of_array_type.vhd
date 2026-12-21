-- The prefix of 'IMAGE is a scalar type or subtype (LRM 16.2.2); both
-- reference tools reject an array type.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 38..60 bit_vector'image("01") : error
-- CHECK-NEXT: 38..54 bit_vector'image : error
-- CHECK-NEXT: 55..59 "01" : deferred (context)
-- CHECK-NEXT: t.vhd:38..54: error[DT0330]: the prefix of 'image must be a scalar type or subtype, not array type bit_vector
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant c : string := bit_vector'image("01");
end;
