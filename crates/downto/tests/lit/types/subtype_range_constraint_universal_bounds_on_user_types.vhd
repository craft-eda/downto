-- Universal integer bounds fit any integer type and universal real bounds
-- any floating type.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.count : integer range 0 to 100
-- CHECK-NEXT: implicit "=" [work.p.count, work.p.count return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.count, work.p.count return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.count, work.p.count return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.count, work.p.count return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.count, work.p.count return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.count, work.p.count return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p.count, work.p.count return work.p.count]
-- CHECK-NEXT: implicit maximum [work.p.count, work.p.count return work.p.count]
-- CHECK-NEXT: implicit to_string [work.p.count return std.standard.string]
-- CHECK-NEXT: implicit "+" [work.p.count, work.p.count return work.p.count]
-- CHECK-NEXT: implicit "-" [work.p.count, work.p.count return work.p.count]
-- CHECK-NEXT: implicit "+" [work.p.count return work.p.count]
-- CHECK-NEXT: implicit "-" [work.p.count return work.p.count]
-- CHECK-NEXT: implicit "abs" [work.p.count return work.p.count]
-- CHECK-NEXT: implicit "*" [work.p.count, work.p.count return work.p.count]
-- CHECK-NEXT: implicit "/" [work.p.count, work.p.count return work.p.count]
-- CHECK-NEXT: implicit "mod" [work.p.count, work.p.count return work.p.count]
-- CHECK-NEXT: implicit "rem" [work.p.count, work.p.count return work.p.count]
-- CHECK-NEXT: implicit "**" [work.p.count, std.standard.integer return work.p.count]
-- CHECK-NEXT: type work.p.ratio : floating range 0.0 to 1.0
-- CHECK-NEXT: implicit "=" [work.p.ratio, work.p.ratio return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.ratio, work.p.ratio return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.ratio, work.p.ratio return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.ratio, work.p.ratio return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.ratio, work.p.ratio return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.ratio, work.p.ratio return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p.ratio, work.p.ratio return work.p.ratio]
-- CHECK-NEXT: implicit maximum [work.p.ratio, work.p.ratio return work.p.ratio]
-- CHECK-NEXT: implicit to_string [work.p.ratio return std.standard.string]
-- CHECK-NEXT: implicit "+" [work.p.ratio, work.p.ratio return work.p.ratio]
-- CHECK-NEXT: implicit "-" [work.p.ratio, work.p.ratio return work.p.ratio]
-- CHECK-NEXT: implicit "+" [work.p.ratio return work.p.ratio]
-- CHECK-NEXT: implicit "-" [work.p.ratio return work.p.ratio]
-- CHECK-NEXT: implicit "abs" [work.p.ratio return work.p.ratio]
-- CHECK-NEXT: implicit "*" [work.p.ratio, work.p.ratio return work.p.ratio]
-- CHECK-NEXT: implicit "/" [work.p.ratio, work.p.ratio return work.p.ratio]
-- CHECK-NEXT: implicit "**" [work.p.ratio, std.standard.integer return work.p.ratio]
-- CHECK-NEXT: subtype work.p.small : work.p.count range 0 to 9
-- CHECK-NEXT: subtype work.p.half : work.p.ratio range 0.0 to 0.5
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type count is range 0 to 100;
  type ratio is range 0.0 to 1.0;
  subtype small is count range 0 to 9;
  subtype half is ratio range 0.0 to 0.5;
end;
