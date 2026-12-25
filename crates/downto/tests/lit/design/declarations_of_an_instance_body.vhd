-- A declaration in the body of a package instance is named by way of that
-- body: a type, and a package that lacks the word `body` and so is another
-- one than that of the declaration (DS-3, LRM 4.8, 4.9).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK: unit 0: work.top(a)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: std.standard.integer range 1 to 2
-- CHECK-NEXT: type 2: std.standard.integer range 0 to 7
-- CHECK-NEXT: type 3: list = work.top(a).lib(body).list array (type 1 range 1 to 2) of type 2
-- CHECK-NEXT: type 4: state = work.top(a).own(body).state enumeration (idle, busy) range idle to busy
-- CHECK-NEXT: unknown 0: the value of constant n: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of constant n is not evaluated (deferred-constant) (in work.top(a))
-- CHECK-NEXT: constant w of work.top(a).lib : type 0 = 7 at
-- CHECK-NEXT: constant total of work.top(a).lib : type 0 = 14 at
-- CHECK-NEXT: constant parts of work.top(a).lib(body) : type 3 = (7, 7) (1 to 2) at
-- CHECK-NEXT: constant w of work.top(a).own : type 0 = 9 at
-- CHECK-NEXT: constant n of work.top(a).own.nest : type 0 = unknown 0 at
-- CHECK-NEXT: constant first of work.top(a).own(body) : type 4 = busy at
-- CHECK-NEXT: constant n of work.top(a).own(body).nest : type 0 = 9 at
-- FILE: t.vhd
package g is
  generic (w : natural);
  constant total : natural;
end package;

package body g is
  type list is array (1 to 2) of natural range 0 to w;
  constant parts : list := (w, w);
  constant total : natural := parts(1) + parts(2);
end package body;

entity top is
end entity;

architecture a of top is
  package near is
    generic (w : natural);
    package nest is
      constant n : natural;
    end package;
  end package;
  package body near is
    type state is (idle, busy);
    constant first : state := busy;
    package nest is
      constant n : natural := w;
    end package;
  end package body;
  package lib is new work.g generic map (w => 7);
  package own is new near generic map (w => 9);
begin
end architecture;
