-- A generic type, subprogram or package of a package header that its map
-- associates with itself, also through another generic, denotes nothing, so
-- the actual is not the subtype, subprogram or instance the association needs
-- (LRM 6.5.7.2). A cycle is reported once.
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:105..106: error[DT0224]: generic t is associated with t itself, so it denotes nothing (LRM 6.5.7.2)
-- CHECK: t.vhd:195..196: error[DT0224]: generic f is associated with f itself, so it denotes nothing (LRM 6.5.7.2)
-- CHECK: t.vhd:300..301: error[DT0224]: generic i is associated with i itself, so it denotes nothing (LRM 6.5.7.2)
-- CHECK: t.vhd:395..396: error[DT0224]: generic t is associated with t itself, through other generics of this map, so it denotes nothing (LRM 6.5.7.2)
-- CHECK-NOT: error
-- FILE: t.vhd
package g is
  generic (k : integer);
end package;
package p1 is
  generic (type t);
  generic map (t => t);
end package;
package p2 is
  generic (function f return integer);
  generic map (f => f);
end package;
package p3 is
  generic (package i is new work.g generic map (<>));
  generic map (i => i);
end package;
package p4 is
  generic (type s; type t; type u);
  generic map (s => t, t => u, u => t);
end package;
