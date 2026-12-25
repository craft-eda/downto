-- Packages whose bodies instantiate each other are accepted by default, as
-- LRM 4.9 does not reject the declarations themselves: the deviation DT0916,
-- which --strict reports.
-- RUN: downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- FILE: t.vhd
package a is
  generic (k : integer);
end package;
package b is
  generic (k : integer);
end package;
package c is
  generic (k : integer);
end package;
package body a is
  package i is new work.b generic map (k => 1);
end package body;
package body b is
  procedure p is
    package i is new work.c generic map (k => 1);
  begin
  end procedure;
end package body;
package body c is
  alias h is work.a;
  package i is new h generic map (k => 1);
end package body;
package d is
  generic (k : integer);
end package;
package body d is
  package i is new work.a generic map (k => 1);
end package body;
