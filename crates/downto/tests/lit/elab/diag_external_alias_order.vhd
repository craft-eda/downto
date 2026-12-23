-- An alias of an external name denotes the object of the name (LRM 6.6.2),
-- so each read of the alias during elaboration reads that object, which
-- must already be elaborated (LRM 14.2): in the value of a constant and in
-- a generic actual before the instance, but not after it. Each such read is
-- reported where the alias is read, and the name then has no value at any
-- of its reads, so what depends on it is unknown and not reported again.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   constant k0 : ?
-- CHECK-NEXT:   external constant .top.later.g : integer -> :top:later:g
-- CHECK-NEXT:   before: work.leaf(a)
-- CHECK-NEXT:     generic g : ?
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:     signal s : bit
-- CHECK-NEXT:   later: work.leaf(a)
-- CHECK-NEXT:     generic g : integer = 7
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:     signal s : bit
-- CHECK-NEXT:   last: work.leaf(a)
-- CHECK-NEXT:     generic g : ?
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:     signal s : bit
-- CHECK-NEXT: t.vhd:279..280: error[DT0465]: g at :top:later:g is not yet elaborated where alias a of the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NEXT: t.vhd:334..335: error[DT0465]: g at :top:later:g is not yet elaborated where alias a of the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is generic (g : integer := 3); port (d : in bit := '0'); end entity;
architecture a of leaf is signal s : bit; begin end architecture;
entity top is end entity;
architecture rtl of top is
  alias a is << constant .top.later.g : integer >>;
  constant k0 : integer := a;
begin
  before : entity work.leaf generic map (g => a);
  later  : entity work.leaf generic map (g => 7);
  last : entity work.leaf generic map (g => a);
end architecture;
