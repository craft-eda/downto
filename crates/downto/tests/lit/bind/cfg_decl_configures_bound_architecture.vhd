-- A block configuration inside a component configuration configures the
-- architecture of the bound entity, so its labels resolve there (LRM 3.4.3).
-- RUN: downto bind --unit work.c e.vhd | FileCheck %s
-- CHECK: work.c configuration e.vhd
-- CHECK-NEXT: 286..289 top -> work.top@entity
-- CHECK-NEXT: 299..302 rtl -> work.top(rtl)@architecture
-- CHECK-NEXT: 311..312 u -> work.top(rtl).u@label
-- CHECK-NEXT: 315..319 comp -> work.top(rtl).comp@component
-- CHECK-NEXT: 337..341 work -> work@library
-- CHECK-NEXT: 342..346 leaf -> work.leaf@entity
-- CHECK-NEXT: 347..348 a -> work.leaf(a)@architecture
-- CHECK-NEXT: 361..362 a -> work.leaf(a)@architecture
-- CHECK-NEXT: 375..380 inner -> work.leaf(a).inner@label
-- CHECK-NEXT: 383..385 sc -> work.leaf(a).sc@component
-- CHECK-NEXT: 407..411 work -> work@library
-- CHECK-NEXT: 412..415 sub -> work.sub@entity
-- CHECK-NEXT: 416..417 s -> work.sub(s)@architecture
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
begin
  u : comp;
end;
configuration c of top is
  for rtl
    for u : comp
      use entity work.leaf(a);
      for a
        for inner : sc
          use entity work.sub(s);
        end for;
      end for;
    end for;
  end for;
end;
