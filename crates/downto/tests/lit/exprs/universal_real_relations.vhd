-- The real counterparts: universal real expressions compared with each
-- other, with a mixed universal product, and with REAL and user floating
-- objects (LRM 9.3.6). Both reference tools accept them.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 37..49 0.0 to 100.0 : universal_real range
-- CHECK-NEXT: 37..40 0.0 : universal_real
-- CHECK-NEXT: 44..49 100.0 : universal_real
-- CHECK-NEXT: 74..77 3.0 : std.standard.real (from universal_real)
-- CHECK-NEXT: 106..109 3.0 : work.p.my_real (from universal_real)
-- CHECK-NEXT: 137..152 1.5 + 2.0 > 3.0 : std.standard.boolean via implicit ">" [universal_real, universal_real] of universal_real
-- CHECK-NEXT: 137..146 1.5 + 2.0 : universal_real via implicit "+" [universal_real, universal_real] of universal_real
-- CHECK-NEXT: 137..140 1.5 : universal_real
-- CHECK-NEXT: 143..146 2.0 : universal_real
-- CHECK-NEXT: 149..152 3.0 : universal_real
-- CHECK-NEXT: 180..201 1.5 * 2.0 > 1.0 + 2.0 : std.standard.boolean via implicit ">" [universal_real, universal_real] of universal_real
-- CHECK-NEXT: 180..189 1.5 * 2.0 : universal_real via implicit "*" [universal_real, universal_real] of universal_real
-- CHECK-NEXT: 180..183 1.5 : universal_real
-- CHECK-NEXT: 186..189 2.0 : universal_real
-- CHECK-NEXT: 192..201 1.0 + 2.0 : universal_real via implicit "+" [universal_real, universal_real] of universal_real
-- CHECK-NEXT: 192..195 1.0 : universal_real
-- CHECK-NEXT: 198..201 2.0 : universal_real
-- CHECK-NEXT: 229..264 (1.0 + 2.0) * 3.0 /= 2.0 ** 2 - 1.0 : std.standard.boolean via implicit "/=" [universal_real, universal_real] of universal_real
-- CHECK-NEXT: 229..246 (1.0 + 2.0) * 3.0 : universal_real via implicit "*" [universal_real, universal_real] of universal_real
-- CHECK-NEXT: 229..240 (1.0 + 2.0) : universal_real
-- CHECK-NEXT: 230..239 1.0 + 2.0 : universal_real via implicit "+" [universal_real, universal_real] of universal_real
-- CHECK-NEXT: 230..233 1.0 : universal_real
-- CHECK-NEXT: 236..239 2.0 : universal_real
-- CHECK-NEXT: 243..246 3.0 : universal_real
-- CHECK-NEXT: 250..264 2.0 ** 2 - 1.0 : universal_real via implicit "-" [universal_real, universal_real] of universal_real
-- CHECK-NEXT: 250..258 2.0 ** 2 : universal_real via implicit "**" [universal_real, std.standard.integer] of universal_real
-- CHECK-NEXT: 250..253 2.0 : universal_real
-- CHECK-NEXT: 257..258 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 261..264 1.0 : universal_real
-- CHECK-NEXT: 292..314 1.0 / 2.0 < 0.75 * 1.0 : std.standard.boolean via implicit "<" [universal_real, universal_real] of universal_real
-- CHECK-NEXT: 292..301 1.0 / 2.0 : universal_real via implicit "/" [universal_real, universal_real] of universal_real
-- CHECK-NEXT: 292..295 1.0 : universal_real
-- CHECK-NEXT: 298..301 2.0 : universal_real
-- CHECK-NEXT: 304..314 0.75 * 1.0 : universal_real via implicit "*" [universal_real, universal_real] of universal_real
-- CHECK-NEXT: 304..308 0.75 : universal_real
-- CHECK-NEXT: 311..314 1.0 : universal_real
-- CHECK-NEXT: 342..355 1.5 * 2 > 1.0 : std.standard.boolean via implicit ">" [universal_real, universal_real] of universal_real
-- CHECK-NEXT: 342..349 1.5 * 2 : universal_real via implicit "*" [universal_real, universal_integer] of universal_real
-- CHECK-NEXT: 342..345 1.5 : universal_real
-- CHECK-NEXT: 348..349 2 : universal_integer
-- CHECK-NEXT: 352..355 1.0 : universal_real
-- CHECK-NEXT: 383..396 r = 1.0 + 2.0 : std.standard.boolean via implicit "=" [std.standard.real, std.standard.real] of std.standard.real
-- CHECK-NEXT: 383..384 r : std.standard.real
-- CHECK-NEXT: 387..396 1.0 + 2.0 : std.standard.real via implicit "+" [std.standard.real, std.standard.real] of std.standard.real
-- CHECK-NEXT: 387..390 1.0 : std.standard.real (from universal_real)
-- CHECK-NEXT: 393..396 2.0 : std.standard.real (from universal_real)
-- CHECK-NEXT: 424..438 mr < 1.0 * 2.0 : std.standard.boolean via implicit "<" [work.p.my_real, work.p.my_real] of work.p.my_real
-- CHECK-NEXT: 424..426 mr : work.p.my_real
-- CHECK-NEXT: 429..438 1.0 * 2.0 : work.p.my_real via implicit "*" [work.p.my_real, work.p.my_real] of work.p.my_real
-- CHECK-NEXT: 429..432 1.0 : work.p.my_real (from universal_real)
-- CHECK-NEXT: 435..438 2.0 : work.p.my_real (from universal_real)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type my_real is range 0.0 to 100.0;
  constant r : real := 3.0;
  constant mr : my_real := 3.0;
  constant a : boolean := 1.5 + 2.0 > 3.0;
  constant b : boolean := 1.5 * 2.0 > 1.0 + 2.0;
  constant c : boolean := (1.0 + 2.0) * 3.0 /= 2.0 ** 2 - 1.0;
  constant d : boolean := 1.0 / 2.0 < 0.75 * 1.0;
  constant f : boolean := 1.5 * 2 > 1.0;
  constant g : boolean := r = 1.0 + 2.0;
  constant h : boolean := mr < 1.0 * 2.0;
end;
