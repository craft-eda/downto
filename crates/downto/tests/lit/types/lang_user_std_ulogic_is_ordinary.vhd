-- A user type named STD_ULOGIC in another package is not the IEEE one, so
-- its arrays have no matching relations.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.std_ulogic : enumeration ('U', 'X', '0', '1')
-- CHECK-NEXT: implicit "=" [work.p.std_ulogic, work.p.std_ulogic return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.std_ulogic, work.p.std_ulogic return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.std_ulogic, work.p.std_ulogic return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.std_ulogic, work.p.std_ulogic return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.std_ulogic, work.p.std_ulogic return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.std_ulogic, work.p.std_ulogic return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p.std_ulogic, work.p.std_ulogic return work.p.std_ulogic]
-- CHECK-NEXT: implicit maximum [work.p.std_ulogic, work.p.std_ulogic return work.p.std_ulogic]
-- CHECK-NEXT: implicit to_string [work.p.std_ulogic return std.standard.string]
-- CHECK-NEXT: literal work.p.'U' : work.p.std_ulogic
-- CHECK-NEXT: literal work.p.'X' : work.p.std_ulogic
-- CHECK-NEXT: literal work.p.'0' : work.p.std_ulogic
-- CHECK-NEXT: literal work.p.'1' : work.p.std_ulogic
-- CHECK-NEXT: type work.p.row : array (0 to 3 : std.standard.integer) of work.p.std_ulogic
-- CHECK-NEXT: implicit "=" [work.p.row, work.p.row return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.row, work.p.row return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.row, work.p.row return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.row, work.p.row return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.row, work.p.row return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.row, work.p.row return std.standard.boolean]
-- CHECK-NEXT: implicit "&" [work.p.row, work.p.row return work.p.row]
-- CHECK-NEXT: implicit "&" [work.p.row, work.p.std_ulogic return work.p.row]
-- CHECK-NEXT: implicit "&" [work.p.std_ulogic, work.p.row return work.p.row]
-- CHECK-NEXT: implicit "&" [work.p.std_ulogic, work.p.std_ulogic return work.p.row]
-- CHECK-NEXT: implicit minimum [work.p.row, work.p.row return work.p.row]
-- CHECK-NEXT: implicit maximum [work.p.row, work.p.row return work.p.row]
-- CHECK-NEXT: implicit minimum [work.p.row return work.p.std_ulogic]
-- CHECK-NEXT: implicit maximum [work.p.row return work.p.std_ulogic]
-- CHECK-NEXT: implicit to_string [work.p.row return std.standard.string]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type std_ulogic is ('U', 'X', '0', '1');
  type row is array (0 to 3) of std_ulogic;
end;
