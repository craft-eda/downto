-- An alias of an external signal used as a port actual associates the
-- signal the name denotes (LRM 6.6.2, 6.5.7.1), which must already be
-- elaborated (LRM 14.2): each association before the instance that
-- declares it is reported once, at the actual, and the one after it is not.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   external signal .top.core.fin : bit -> :top:core:fin
-- CHECK-NEXT:   monitor: work.watcher(a)
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:   monitor2: work.watcher(a)
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:   core: work.core(a)
-- CHECK-NEXT:     port fin : out bit
-- CHECK-NEXT:   monitor3: work.watcher(a)
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT: t.vhd:316..324: error[DT0465]: fin at :top:core:fin is not yet elaborated where alias finished of the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NEXT: t.vhd:375..383: error[DT0465]: fin at :top:core:fin is not yet elaborated where alias finished of the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity watcher is port (d : in bit); end; architecture a of watcher is begin end;
entity core is port (fin : out bit); end; architecture a of core is begin end;
entity top is end entity;
architecture rtl of top is
  alias finished is << signal .top.core.fin : bit >>;
begin
  monitor : entity work.watcher port map (finished);
  monitor2 : entity work.watcher port map (d => finished);
  core : entity work.core;
  monitor3 : entity work.watcher port map (finished);
end architecture;
