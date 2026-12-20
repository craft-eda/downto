-- When a use clause makes both an implicit operation and an explicit
-- homograph of it potentially visible, only the explicit one becomes
-- directly visible (LRM 12.4).
-- RUN: downto types --unit work.q --overloads = t.vhd | FileCheck %s
-- CHECK: work.q package t.vhd
-- CHECK-NEXT: constant work.q.x : work.p.t
-- CHECK-NEXT: constant work.q.same : std.standard.boolean
-- CHECK-NEXT: overloads "="
-- CHECK-NEXT: hidden implicit "=" of work.p.t [work.p.t, work.p.t return std.standard.boolean] by work.p."="
-- CHECK-NEXT: visible implicit "=" of std.standard.bit [std.standard.bit, std.standard.bit return std.standard.boolean]
-- CHECK-NEXT: visible implicit "=" of std.standard.bit_vector [std.standard.bit_vector, std.standard.bit_vector return std.standard.boolean]
-- CHECK-NEXT: visible implicit "=" of std.standard.boolean [std.standard.boolean, std.standard.boolean return std.standard.boolean]
-- CHECK-NEXT: visible implicit "=" of std.standard.boolean_vector [std.standard.boolean_vector, std.standard.boolean_vector return std.standard.boolean]
-- CHECK-NEXT: visible implicit "=" of std.standard.character [std.standard.character, std.standard.character return std.standard.boolean]
-- CHECK-NEXT: visible implicit "=" of std.standard.file_open_kind [std.standard.file_open_kind, std.standard.file_open_kind return std.standard.boolean]
-- CHECK-NEXT: visible implicit "=" of std.standard.file_open_status [std.standard.file_open_status, std.standard.file_open_status return std.standard.boolean]
-- CHECK-NEXT: visible implicit "=" of std.standard.integer [std.standard.integer, std.standard.integer return std.standard.boolean]
-- CHECK-NEXT: visible implicit "=" of std.standard.integer_vector [std.standard.integer_vector, std.standard.integer_vector return std.standard.boolean]
-- CHECK-NEXT: visible implicit "=" of std.standard.real [std.standard.real, std.standard.real return std.standard.boolean]
-- CHECK-NEXT: visible implicit "=" of std.standard.real_vector [std.standard.real_vector, std.standard.real_vector return std.standard.boolean]
-- CHECK-NEXT: visible implicit "=" of std.standard.severity_level [std.standard.severity_level, std.standard.severity_level return std.standard.boolean]
-- CHECK-NEXT: visible implicit "=" of std.standard.string [std.standard.string, std.standard.string return std.standard.boolean]
-- CHECK-NEXT: visible implicit "=" of std.standard.time [std.standard.time, std.standard.time return std.standard.boolean]
-- CHECK-NEXT: visible implicit "=" of std.standard.time_vector [std.standard.time_vector, std.standard.time_vector return std.standard.boolean]
-- CHECK-NEXT: visible work.p."=" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type t is range 0 to 9;
  function "=" (a, b : t) return boolean;
end;
use work.p.all;
package q is
  constant x : t := 1;
  constant same : boolean := x = x;
end;
