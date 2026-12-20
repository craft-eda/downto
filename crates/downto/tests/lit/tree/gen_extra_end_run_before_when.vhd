entity e is end;
architecture a of e is
  signal s, x : bit;
begin
  g: case x generate
    when alt: '0' =>
      s <= x;
    end alt; end; end alt; end;
    when others =>
      s <= x;
  end generate g;
  s <= x;
end;
