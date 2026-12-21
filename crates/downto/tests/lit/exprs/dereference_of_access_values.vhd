-- .all of an access variable, of a function call returning an access
-- value and before an element or attribute designates the object of the
-- designated type, and a selected element of an access prefix dereferences
-- implicitly (LRM 8.3).
-- RUN: downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 226..242 new rec'(n => 1) : work.e(a).rec_ptr
-- CHECK-NEXT: 230..242 rec'(n => 1) : work.e(a).rec qualified
-- CHECK-NEXT: 234..242 (n => 1) : work.e(a).rec
-- CHECK-NEXT: 240..241 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 273..291 new string'("abc") : work.e(a).line_ptr
-- CHECK-NEXT: 277..291 string'("abc") : std.standard.string qualified
-- CHECK-NEXT: 284..291 ("abc") : std.standard.string
-- CHECK-NEXT: 285..290 "abc" : std.standard.string
-- CHECK-NEXT: 358..359 r : work.e(a).rec_ptr
-- CHECK-NEXT: 382..383 i : std.standard.integer
-- CHECK-NEXT: 387..394 r.all.n : std.standard.integer element n
-- CHECK-NEXT: 387..392 r.all : work.e(a).rec dereference
-- CHECK-NEXT: 387..388 r : work.e(a).rec_ptr
-- CHECK-NEXT: 400..401 i : std.standard.integer
-- CHECK-NEXT: 405..408 r.n : std.standard.integer element n
-- CHECK-NEXT: 405..406 r : work.e(a).rec_ptr
-- CHECK-NEXT: 414..415 i : std.standard.integer
-- CHECK-NEXT: 419..428 get.all.n : std.standard.integer element n
-- CHECK-NEXT: 419..426 get.all : work.e(a).rec dereference
-- CHECK-NEXT: 419..422 get : work.e(a).rec_ptr via work.e(a).process#1.get
-- CHECK-NEXT: 441..476 l.all & integer'image(l.all'length) : std.standard.string via implicit "&" [std.standard.string, std.standard.string] of std.standard.string
-- CHECK-NEXT: 441..446 l.all : std.standard.string dereference
-- CHECK-NEXT: 441..442 l : work.e(a).line_ptr
-- CHECK-NEXT: 449..476 integer'image(l.all'length) : std.standard.string attribute image
-- CHECK-NEXT: 463..475 l.all'length : std.standard.integer (from universal_integer) attribute length
-- CHECK-NEXT: 463..468 l.all : std.standard.string dereference
-- CHECK-NEXT: 463..464 l : work.e(a).line_ptr
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  type rec is record
    n : integer;
  end record;
  type rec_ptr is access rec;
  type line_ptr is access string;
begin
  process
    variable i : integer;
    variable r : rec_ptr := new rec'(n => 1);
    variable l : line_ptr := new string'("abc");
    impure function get return rec_ptr is
    begin
      return r;
    end;
  begin
    i := r.all.n;
    i := r.n;
    i := get.all.n;
    report l.all & integer'image(l.all'length);
    wait;
  end process;
end;
