-- An interface package that names the package it is a generic of denotes no
-- instance (LRM 4.9, 6.5.5). The error is reported once, and elaboration of
-- a design beside it ends.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(x)
-- CHECK-NEXT: t.vhd:59..60: error[DT0218]: an interface package inside package h names that package
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
package n is
  package h is
    generic (package ip is new h generic map (<>));
    constant c : integer := ip.c;
  end package;
end package;
entity top is end entity;
architecture x of top is
begin
end architecture;
