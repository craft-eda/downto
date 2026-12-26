-- An uninstantiated package in the place of a package instance is an error
-- (LRM 6.5.7.2). The component of it is one declaration, which the design
-- lists once.
-- RUN: not downto design --format=json --top work.top t.vhd | FileCheck %s
-- CHECK: {"format":"downto-design","version":3,"files":[{"path":"t.vhd","library":"work"}],"configuration":null,"top":1,"units":[{"library":"work","entity":"bar","architecture":"x","entity_span":[0,7,10],"architecture_span":[0,39,40],"declarations":[],"types":[],"unknowns":[],"generics":[],"ports":[],"objects":[],"globals":[],"regions":[{"parent":null,"label":null,"kind":"design_entity","undeclared":null,"span":[0,39,40]}],"instances":[],"children":[],"processes":null,"subprograms":null,"exprs":null,"stmts":null,"attributes":null,"pending":["processes","subprograms","attributes"]},{"library":"work","entity":"top","architecture":"a","entity_span":[0,374,377],"architecture_span":[0,406,407],"declarations":[{"library":"work","path":[{"name":{"name":"gp","signature":null,"homograph":0}},{"name":{"name":"bar","signature":null,"homograph":0}}],"uninstantiated":null,"span":[0,126,129]},{"library":"work","path":[{"name":{"name":"i1","signature":null,"homograph":0}},{"name":{"name":"bar","signature":null,"homograph":0}}],"uninstantiated":0,"span":[0,126,129]}],"types":[],"unknowns":[],"generics":[],"ports":[],"objects":[],"globals":[],"regions":[{"parent":null,"label":null,"kind":"design_entity","undeclared":null,"span":[0,406,407]}],"instances":[{"label":"u2","region":0,"binding":{"unit":{"unit":0,"component":0,"configuration":null}},"connections":[],"span":[0,426,428]},{"label":"u4","region":0,"binding":{"unit":{"unit":1,"component":1,"configuration":null}},"connections":[],"span":[0,443,445]}],"children":[0,0],"processes":null,"subprograms":null,"exprs":null,"stmts":null,"attributes":null,"pending":["processes","subprograms","attributes"]}]}
-- FILE: t.vhd
entity bar is end entity;
architecture x of bar is begin end architecture;
package gp is
  generic (k : integer);
  component bar is end component;
end package;
package i1 is new work.gp generic map (k => 1);
package gi is
  generic (package ip is new work.gp generic map (<>));
  alias n is ip.bar;
end package;
package q is new work.gi generic map (ip => work.gp);
entity top is end entity;
architecture a of top is
begin
  u2 : work.q.n;
  u4 : work.i1.bar;
end architecture;
