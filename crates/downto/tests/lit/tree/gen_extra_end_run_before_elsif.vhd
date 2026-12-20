entity e is end;
architecture a of e is
  signal s, x : bit;
begin
  g: if alt: true generate
    s <= x;
  end alt; end; end alt; end;
  elsif b: false generate
    s <= x;
  end b;
  end generate g;
  s <= x;
end;
