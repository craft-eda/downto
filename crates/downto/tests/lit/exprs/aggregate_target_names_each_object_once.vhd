-- An aggregate target whose elements are locally static names of
-- distinct objects, or of distinct elements of one, with a discrete range
-- choice for an element of the aggregate type (LRM 10.5.2.1, 10.6.2.1).
-- NVC accepts it; GHDL rejects the discrete range choice, against the
-- text.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 87..93 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 87..88 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 92..93 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 104..112 (s0, s1) : std.standard.bit_vector
-- CHECK-NEXT: 105..107 s0 : std.standard.bit
-- CHECK-NEXT: 109..111 s1 : std.standard.bit
-- CHECK-NEXT: 116..117 w : std.standard.bit_vector
-- CHECK-NEXT: 229..235 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 229..230 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 234..235 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 266..272 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 266..267 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 271..272 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 309..315 (x, y) : std.standard.bit_vector
-- CHECK-NEXT: 310..311 x : std.standard.bit
-- CHECK-NEXT: 313..314 y : std.standard.bit
-- CHECK-NEXT: 319..320 w : std.standard.bit_vector
-- CHECK-NEXT: 326..335 (h, x, y) : std.standard.bit_vector
-- CHECK-NEXT: 327..328 h : std.standard.bit_vector
-- CHECK-NEXT: 330..331 x : std.standard.bit
-- CHECK-NEXT: 333..334 y : std.standard.bit
-- CHECK-NEXT: 339..340 v : std.standard.bit_vector
-- CHECK-NEXT: 346..375 (0 to 1 => h, 2 => x, 3 => y) : std.standard.bit_vector
-- CHECK-NEXT: 347..353 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 347..348 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 352..353 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 357..358 h : std.standard.bit_vector
-- CHECK-NEXT: 360..361 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 365..366 x : std.standard.bit
-- CHECK-NEXT: 368..369 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 373..374 y : std.standard.bit
-- CHECK-NEXT: 379..380 v : std.standard.bit_vector
-- CHECK-NEXT: 386..398 (v(0), v(1)) : std.standard.bit_vector
-- CHECK-NEXT: 387..391 v(0) : std.standard.bit index
-- CHECK-NEXT: 387..388 v : std.standard.bit_vector
-- CHECK-NEXT: 389..390 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 393..397 v(1) : std.standard.bit index
-- CHECK-NEXT: 393..394 v : std.standard.bit_vector
-- CHECK-NEXT: 395..396 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 402..403 h : std.standard.bit_vector
-- CHECK-NEXT: 409..419 (r.a, r.b) : std.standard.bit_vector
-- CHECK-NEXT: 410..413 r.a : std.standard.bit element a
-- CHECK-NEXT: 410..411 r : work.e(a).process#1.rec
-- CHECK-NEXT: 415..418 r.b : std.standard.bit element b
-- CHECK-NEXT: 415..416 r : work.e(a).process#1.rec
-- CHECK-NEXT: 423..424 h : std.standard.bit_vector
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
  signal s0, s1 : bit;
  signal w : bit_vector(0 to 1);
begin
  (s0, s1) <= w;
  process
    type rec is record a, b : bit; end record;
    variable x, y : bit;
    variable v : bit_vector(0 to 3);
    variable h : bit_vector(0 to 1);
    variable r : rec;
  begin
    (x, y) := w;
    (h, x, y) := v;
    (0 to 1 => h, 2 => x, 3 => y) := v;
    (v(0), v(1)) := h;
    (r.a, r.b) := h;
    wait;
  end process;
end;
