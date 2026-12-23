-- The object an external name denotes must already be elaborated where the
-- name is evaluated during elaboration (LRM 14.2): in the value of a
-- constant, a generic actual or a port actual. Declarations and statements
-- are elaborated in order, an instance with its whole hierarchy where it
-- stands (LRM 14.4, 14.5), so such a name may denote objects of instances
-- and blocks before it but not after it. Of two blocks naming each other's
-- constants, the first is reported, and a constant that names itself is
-- not elaborated where it is read. A name read too early gets no value.
-- An alias declares a name only, and a process reads its signals during
-- simulation, so both may name objects elaborated later.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   constant early : ?
-- CHECK-NEXT:   constant itself : ?
-- CHECK-NEXT:   external constant .top.later.g : integer -> :top:later:g
-- CHECK-NEXT:   external signal .top.later.s : bit -> :top:later:s
-- CHECK-NEXT:   external constant .top.itself : integer -> :top:itself
-- CHECK-NEXT:   external constant .top.later.g : integer -> :top:later:g
-- CHECK-NEXT:   external signal .top.later.s : bit -> :top:later:s
-- CHECK-NEXT:   external signal .top.later.s : bit -> :top:later:s
-- CHECK-NEXT:   external constant .top.second.mine : integer -> :top:second:mine
-- CHECK-NEXT:   external signal .top.before.s : bit -> :top:before:s
-- CHECK-NEXT:   first: block
-- CHECK-NEXT:     constant mine : integer = 1
-- CHECK-NEXT:     constant theirs : ?
-- CHECK-NEXT:     external constant .top.second.mine : integer -> :top:second:mine
-- CHECK-NEXT:   second: block
-- CHECK-NEXT:     constant mine : integer = 1
-- CHECK-NEXT:     external constant .top.first.mine : integer -> :top:first:mine
-- CHECK-NEXT:   before: work.leaf(a)
-- CHECK-NEXT:     generic g : ?
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:     signal s : bit
-- CHECK-NEXT:   later: work.leaf(a)
-- CHECK-NEXT:     generic g : integer = 1
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:     signal s : bit
-- CHECK-NEXT:   watch: process
-- CHECK-NEXT:     sensitivity ahead, :top:later:s
-- CHECK-NEXT: t.vhd:236..273: error[DT0465]: g at :top:later:g is not yet elaborated where the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NEXT: t.vhd:356..392: error[DT0465]: itself at :top:itself is not yet elaborated where the external name is read during elaboration: the name is in its own declaration (LRM 14.2) (in instance :top)
-- CHECK-NEXT: t.vhd:483..524: error[DT0465]: mine at :top:second:mine is not yet elaborated where the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NEXT: t.vhd:708..745: error[DT0465]: g at :top:later:g is not yet elaborated where the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NEXT: t.vhd:766..797: error[DT0465]: s at :top:later:s is not yet elaborated where the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (g : integer := 3);
  port (d : in bit := '0');
end entity;
architecture a of leaf is
  signal s : bit;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  constant early : integer := << constant .top.later.g : integer >>;
  alias ahead is << signal .top.later.s : bit >>;
  constant itself : integer := << constant .top.itself : integer >>;
begin
  first : block
    constant mine : integer := 1;
    constant theirs : integer := << constant .top.second.mine : integer >>;
  begin
  end block;
  second : block
    constant mine : integer := << constant .top.first.mine : integer >>;
  begin
  end block;
  before : entity work.leaf
    generic map (g => << constant .top.later.g : integer >>)
    port map (d => << signal .top.later.s : bit >>);
  watch : process (ahead, << signal .top.later.s : bit >>)
  begin
  end process;
  later : entity work.leaf
    generic map (g => << constant .top.second.mine : integer >>)
    port map (d => << signal .top.before.s : bit >>);
end architecture;
