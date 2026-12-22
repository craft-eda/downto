-- A block configuration inside a component configuration without a binding
-- indication configures the architecture of the entity the instance is
-- bound to: by a configuration specification of the configured block, or
-- by the default binding (LRM 3.4.2, 3.4.3, 7.3.3).
-- RUN: downto bind --unit work.c e.vhd | FileCheck %s
-- CHECK: work.c configuration e.vhd
-- CHECK-NEXT: 375..378 top -> work.top@entity
-- CHECK-NEXT: 388..391 rtl -> work.top(rtl)@architecture
-- CHECK-NEXT: 400..401 u -> work.top(rtl).u@label
-- CHECK-NEXT: 404..408 comp -> work.top(rtl).comp@component
-- CHECK-NEXT: 419..420 a -> work.leaf(a)@architecture
-- CHECK-NEXT: 433..438 inner -> work.leaf(a).inner@label
-- CHECK-NEXT: 441..443 sc -> work.leaf(a).sc@component
-- CHECK-NEXT: 465..469 work -> work@library
-- CHECK-NEXT: 470..473 sub -> work.sub@entity
-- CHECK-NEXT: 474..475 s -> work.sub(s)@architecture
-- CHECK-NEXT: 531..532 v -> work.top(rtl).v@label
-- CHECK-NEXT: 535..539 leaf -> work.top(rtl).leaf@component
-- CHECK-NEXT: 550..551 a -> work.leaf(a)@architecture
-- CHECK-NEXT: 564..569 inner -> work.leaf(a).inner@label
-- CHECK-NEXT: 572..574 sc -> work.leaf(a).sc@component
-- CHECK-NEXT: 596..600 work -> work@library
-- CHECK-NEXT: 601..604 sub -> work.sub@entity
-- CHECK-NEXT: 605..606 s -> work.sub(s)@architecture
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity sub is
end;
architecture s of sub is
begin
end;
entity leaf is
end;
architecture a of leaf is
  component sc is
  end component;
begin
  inner : sc;
end;
entity top is
end;
architecture rtl of top is
  component comp is
  end component;
  component leaf is
  end component;
  for u : comp use entity work.leaf(a);
begin
  u : comp;
  v : leaf;
end;
configuration c of top is
  for rtl
    for u : comp
      for a
        for inner : sc
          use entity work.sub(s);
        end for;
      end for;
    end for;
    for v : leaf
      for a
        for inner : sc
          use entity work.sub(s);
        end for;
      end for;
    end for;
  end for;
end;
