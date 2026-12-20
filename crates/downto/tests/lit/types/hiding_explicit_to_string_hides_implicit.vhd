-- RUN: downto types --overloads to_string t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.t : enumeration (a, b)
-- CHECK-NEXT: implicit "=" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p.t, work.p.t return work.p.t]
-- CHECK-NEXT: implicit maximum [work.p.t, work.p.t return work.p.t]
-- CHECK-NEXT: implicit to_string [work.p.t return std.standard.string]
-- CHECK-NEXT: literal work.p.a : work.p.t
-- CHECK-NEXT: literal work.p.b : work.p.t
-- CHECK-NEXT: function work.p.to_string : [work.p.t return std.standard.string]
-- CHECK-NEXT: parameter work.p.to_string.x : work.p.t
-- CHECK-NEXT: overloads to_string
-- CHECK-NEXT: hidden implicit to_string of work.p.t [work.p.t return std.standard.string] by work.p.to_string
-- CHECK-NEXT: visible implicit to_string of std.standard.bit [std.standard.bit return std.standard.string]
-- CHECK-NEXT: visible implicit to_string of std.standard.bit_vector [std.standard.bit_vector return std.standard.string]
-- CHECK-NEXT: visible implicit to_string of std.standard.boolean [std.standard.boolean return std.standard.string]
-- CHECK-NEXT: visible implicit to_string of std.standard.character [std.standard.character return std.standard.string]
-- CHECK-NEXT: visible implicit to_string of std.standard.file_open_kind [std.standard.file_open_kind return std.standard.string]
-- CHECK-NEXT: visible implicit to_string of std.standard.file_open_status [std.standard.file_open_status return std.standard.string]
-- CHECK-NEXT: visible implicit to_string of std.standard.integer [std.standard.integer return std.standard.string]
-- CHECK-NEXT: visible implicit to_string of std.standard.real [std.standard.real return std.standard.string]
-- CHECK-NEXT: visible implicit to_string of std.standard.real [std.standard.real, std.standard.integer return std.standard.string]
-- CHECK-NEXT: visible implicit to_string of std.standard.real [std.standard.real, std.standard.string return std.standard.string]
-- CHECK-NEXT: visible implicit to_string of std.standard.severity_level [std.standard.severity_level return std.standard.string]
-- CHECK-NEXT: visible implicit to_string of std.standard.time [std.standard.time return std.standard.string]
-- CHECK-NEXT: visible implicit to_string of std.standard.time [std.standard.time, std.standard.time return std.standard.string]
-- CHECK-NEXT: visible work.p.to_string [work.p.t return std.standard.string]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type t is (a, b);
  function to_string(x : t) return string;
end;
