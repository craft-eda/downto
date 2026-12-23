-- A package pathname names a library, then packages or package instances
-- down to the object (LRM 8.7). An uninstantiated package declares no
-- object a name may denote. A name the package does not declare is
-- reported when names are resolved, an object of another class or a view
-- of another type as for the other pathnames. A constant of a package
-- instance has the value its generics give it.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   constant uninstantiated : ?
-- CHECK-NEXT:   constant missing : ?
-- CHECK-NEXT:   constant of_signal : ?
-- CHECK-NEXT:   constant of_type : ?
-- CHECK-NEXT:   constant ok_instance : natural = 6
-- CHECK-NEXT:   constant ok_plain : natural = 4
-- CHECK-NEXT:   external constant @work.gen.twice : natural -> ?
-- CHECK-NEXT:   external constant @work.plain.nothere : natural -> ?
-- CHECK-NEXT:   external constant @work.plain.flag : bit -> ?
-- CHECK-NEXT:   external constant @work.plain.k : bit -> ?
-- CHECK-NEXT:   external constant @work.three.twice : natural -> @work.three.twice
-- CHECK-NEXT:   external constant @work.plain.k : natural -> @work.plain.k
-- CHECK-NEXT: t.vhd:314..354: error[DT0459]: @work.gen is an uninstantiated package, so the pathname @work.gen.twice names no object (LRM 8.7) (in instance :top)
-- CHECK-NEXT: t.vhd:412..419: error[DT0214]: nothere is not declared in package work.plain
-- CHECK-NEXT: t.vhd:464..501: error[DT0462]: the external name is of class constant, but @work.plain.flag is a signal (LRM 8.7) (in instance :top)
-- CHECK-NEXT: t.vhd:531..565: error[DT0463]: the subtype bit of the external name is not of the type of @work.plain.k, natural (LRM 8.7) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gen is
  generic (n : natural);
  constant twice : natural := 2 * n;
end package;
package three is new work.gen generic map (n => 3);
package plain is
  constant k : natural := 4;
  signal flag : bit;
end package;
entity top is
end entity;
architecture rtl of top is
  constant uninstantiated : natural := << constant @work.gen.twice : natural >>;
  constant missing : natural := << constant @work.plain.nothere : natural >>;
  constant of_signal : bit := << constant @work.plain.flag : bit >>;
  constant of_type : bit := << constant @work.plain.k : bit >>;
  constant ok_instance : natural := << constant @work.three.twice : natural >>;
  constant ok_plain : natural := << constant @work.plain.k : natural >>;
begin
end architecture;
