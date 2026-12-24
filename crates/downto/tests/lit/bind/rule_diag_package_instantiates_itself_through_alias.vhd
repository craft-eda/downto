-- An alias of a package denotes the package (LRM 6.6.1), so a package that
-- instantiates an alias of itself, in its body or its declaration, directly
-- or through another alias, instantiates itself (LRM 4.9). Named through its
-- library inside its own declaration, in the alias or in the instantiation
-- itself, the design unit depends on itself (LRM 13.5), which is reported
-- alone.
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:126..127: error[DT0218]: package work.g, which alias h denotes, is instantiated inside itself: in the instance its name denotes the instance, not an uninstantiated package (LRM 4.9)
-- CHECK-NEXT: t.vhd:169..171: error[DT0218]: package work.g, which alias hh denotes, is instantiated inside itself: in the instance its name denotes the instance, not an uninstantiated package (LRM 4.9)
-- CHECK-NEXT: t.vhd:287..288: error[DT0218]: package work.g2, which alias h denotes, is instantiated inside itself: in the instance its name denotes the instance, not an uninstantiated package (LRM 4.9)
-- CHECK-NEXT: t.vhd:381..383: error[DT0211]: design unit work.g3 depends on itself
-- CHECK-NEXT: t.vhd:504..506: error[DT0211]: design unit work.g4 depends on itself
-- CHECK-NEXT: t.vhd:670..671: error[DT0218]: package n, which alias h denotes, is instantiated inside itself: in the instance its name denotes the instance, not an uninstantiated package (LRM 4.9)
-- CHECK-NOT: error
-- FILE: t.vhd
package g is
  generic (k : integer);
end package;
package body g is
  alias h is work.g;
  alias hh is h;
  package i is new h generic map (k => 1);
  package j is new hh generic map (k => 1);
end package body;
package g2 is
  generic (k : integer);
  alias h is g2;
  package i is new h generic map (k => 1);
end package;
package g3 is
  generic (k : integer);
  alias h is work.g3;
  package i is new h generic map (k => 1);
end package;
package g4 is
  generic (k : integer);
  package i is new work.g4 generic map (k => 1);
end package;
entity e is
end entity;
architecture a of e is
  package n is
    generic (k : integer);
    alias h is n;
    package i is new h generic map (k => 1);
  end package n;
begin
end architecture;
