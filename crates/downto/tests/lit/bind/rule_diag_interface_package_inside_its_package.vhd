-- In an instance of a package, the name of the uninstantiated package
-- denotes the instance (LRM 4.9). So an interface package inside a package
-- or its body cannot name that package, itself or through an alias: it needs
-- an uninstantiated one (LRM 6.5.5).
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:140..141: error[DT0218]: an interface package inside package work.g names that package: in an instance its name denotes the instance, not an uninstantiated package (LRM 4.9, 6.5.5)
-- CHECK-NEXT: t.vhd:218..219: error[DT0218]: an interface package inside package work.g, which alias h denotes, names that package: in an instance its name denotes the instance, not an uninstantiated package (LRM 4.9, 6.5.5)
-- CHECK-NEXT: t.vhd:372..374: error[DT0218]: an interface package inside package work.g2 names that package: in an instance its name denotes the instance, not an uninstantiated package (LRM 4.9, 6.5.5)
-- CHECK-NOT: error
-- FILE: t.vhd
package g is
  generic (k : integer);
end package;
package body g is
  alias h is work.g;
  package n is
    generic (package q is new work.g generic map (<>));
  end package n;
  procedure p generic (package q is new h generic map (k => 1)) is
  begin
  end procedure;
end package body;
package g2 is
  generic (k : integer);
  package n is
    generic (package q is new g2 generic map (<>));
  end package n;
end package;
