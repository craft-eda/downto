-- TO_STRING is predefined for a one-dimensional array whose element type is
-- an enumeration type with only character literals (LRM 5.7).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.digit : enumeration ('0', '1', '2')
-- CHECK-NEXT: implicit "=" [work.p.digit, work.p.digit return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.digit, work.p.digit return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.digit, work.p.digit return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.digit, work.p.digit return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.digit, work.p.digit return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.digit, work.p.digit return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p.digit, work.p.digit return work.p.digit]
-- CHECK-NEXT: implicit maximum [work.p.digit, work.p.digit return work.p.digit]
-- CHECK-NEXT: implicit to_string [work.p.digit return std.standard.string]
-- CHECK-NEXT: literal work.p.'0' : work.p.digit
-- CHECK-NEXT: literal work.p.'1' : work.p.digit
-- CHECK-NEXT: literal work.p.'2' : work.p.digit
-- CHECK-NEXT: type work.p.digits : array (std.standard.natural (base std.standard.integer) range <>) of work.p.digit
-- CHECK-NEXT: implicit "=" [work.p.digits, work.p.digits return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.digits, work.p.digits return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.digits, work.p.digits return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.digits, work.p.digits return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.digits, work.p.digits return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.digits, work.p.digits return std.standard.boolean]
-- CHECK-NEXT: implicit "&" [work.p.digits, work.p.digits return work.p.digits]
-- CHECK-NEXT: implicit "&" [work.p.digits, work.p.digit return work.p.digits]
-- CHECK-NEXT: implicit "&" [work.p.digit, work.p.digits return work.p.digits]
-- CHECK-NEXT: implicit "&" [work.p.digit, work.p.digit return work.p.digits]
-- CHECK-NEXT: implicit minimum [work.p.digits, work.p.digits return work.p.digits]
-- CHECK-NEXT: implicit maximum [work.p.digits, work.p.digits return work.p.digits]
-- CHECK-NEXT: implicit minimum [work.p.digits return work.p.digit]
-- CHECK-NEXT: implicit maximum [work.p.digits return work.p.digit]
-- CHECK-NEXT: implicit to_string [work.p.digits return std.standard.string]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type digit is ('0', '1', '2');
  type digits is array (natural range <>) of digit;
end;
