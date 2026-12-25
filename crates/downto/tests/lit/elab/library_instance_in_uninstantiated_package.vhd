-- A package instance declared in a generic package that is not instantiated is
-- not elaborated (LRM 14.2, 4.7): its actual, outside the subtype of its
-- generic, is no error, whether the generic package is a library unit or
-- declared in one.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(t)
-- CHECK-NEXT:   constant c : natural = 1
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (w : natural);
  constant k : natural;
end package;
package body g is
  constant k : natural := w * 10;
end package body;
package a is
  constant x : natural;
end package;
package body a is
  constant x : natural := 2;
end package body;
package gu is
  generic (n : natural);
  package q is new work.g generic map (w => work.a.x - 5);
end package;
package holder is
  package gl is
    generic (n : natural);
    package q is new work.g generic map (w => work.a.x - 5);
  end package;
end package;
entity top is
end entity;
architecture t of top is
  constant c : natural := 1;
begin
end architecture;
