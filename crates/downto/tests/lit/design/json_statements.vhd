-- The JSON of statements: the kind of each with its parts by index, the
-- body before the statement that holds it, and the objects of a process
-- (DS-1, DS-5, DS-8, DS-9, DS-13).
-- RUN: downto design --format=json --top work.top t.vhd | FileCheck %s
-- CHECK: "processes":[{"label":"p","region":0,"origin":"process","postponed":true,"sensitivity":"none","also":[],"locals":[3],"body":[3,6,9,10,11,12,13,14],"span":[1,118,119]}]
-- CHECK-SAME: "exprs":[{"type":0,"kind":{"object":2},"span":[1,164,165]},{"type":2,"kind":{"value":0},"span":[1,196,197]},{"type":1,"kind":{"object":1},"span":[1,201,202]},{"type":0,"kind":{"object":3},"span":[1,230,231]},{"type":3,"kind":{"value":1},"span":[1,234,237]},{"type":4,"kind":{"call":{"callee":{"operation":{"binary":"eq"}},"object":null,"arguments":[3,4]}},"span":[1,230,237]},{"type":4,"kind":{"value":1},"span":[1,251,255]},{"type":0,"kind":{"object":2},"span":[1,315,316]},{"type":0,"kind":{"object":3},"span":[1,338,339]},{"type":3,"kind":{"value":0},"span":[1,343,346]},{"type":1,"kind":{"object":1},"span":[1,399,400]},{"type":0,"kind":{"object":3},"span":[1,429,430]},{"type":3,"kind":{"value":0},"span":[1,434,437]},{"type":0,"kind":{"object":2},"span":[1,484,485]},{"type":0,"kind":{"object":3},"span":[1,499,500]},{"type":0,"kind":{"object":2},"span":[1,506,507]},{"type":0,"kind":{"object":0},"span":[1,532,535]},{"type":0,"kind":{"object":0},"span":[1,542,545]},{"type":3,"kind":{"value":1},"span":[1,548,551]},{"type":4,"kind":{"call":{"callee":{"operation":{"binary":"eq"}},"object":null,"arguments":[17,18]}},"span":[1,542,551]},{"type":5,"kind":{"value":1000000},"span":[1,556,560]},{"type":4,"kind":{"value":0},"span":[1,573,578]},{"type":8,"kind":{"value":{"array":{"ranges":[
-- CHECK-SAME: [1,"to",1]],"elements":[97]}}},"span":[1,586,589]},{"type":9,"kind":{"value":0},"span":[1,599,603]},{"type":8,"kind":{"value":{"array":{"ranges":[
-- CHECK-SAME: [1,"to",1]],"elements":[98]}}},"span":[1,616,619]}]
-- CHECK-SAME: "stmts":[{"label":null,"kind":{"next":{"outward":0,"condition":5}},"span":[1,214,238]},{"label":null,"kind":{"exit":{"outward":0,"condition":null}},"span":[1,269,274]},{"label":null,"kind":{"loop":{"scheme":{"while":6},"body":[1]}},"span":[1,245,290]},{"label":"outer","kind":{"loop":{"scheme":{"for":{"parameter":4,"range":{"dynamic":{"bounds":{"left":1,"direction":"to","right":2}}}}},"body":[0,2]}},"span":[1,179,184]},{"label":null,"kind":{"variable_assign":{"target":8,"value":9}},"span":[1,338,347]},{"label":null,"kind":"null","span":[1,369,374]},{"label":null,"kind":{"case":{"matching":true,"selector":7,"alternatives":[{"choices":[{"value":1}],"body":[4]},{"choices":["others"],"body":[5]}]}},"span":[1,309,389]},{"label":null,"kind":{"variable_assign":{"target":11,"value":12}},"span":[1,429,438]},{"label":null,"kind":"null","span":[1,460,465]},{"label":null,"kind":{"case":{"matching":false,"selector":10,"alternatives":[{"choices":[{"value":1},{"range":[3,"to",4]}],"body":[7]},{"choices":["others"],"body":[8]}]}},"span":[1,394,479]},{"label":null,"kind":{"force":{"target":13,"effective":false,"value":14}},"span":[1,484,501]},{"label":null,"kind":{"release":{"target":15,"effective":true}},"span":[1,506,519]},{"label":null,"kind":{"wait":{"on":[16],"also":[],"until":19,"timeout":20}},"span":[1,524,561]},{"label":null,"kind":{"assert":{"condition":21,"report":22,"severity":23}},"span":[1,566,604]},{"label":null,"kind":{"report":{"message":24,"severity":null}},"span":[1,609,620]}]
-- FILE: t.vhd
entity top is
  port (clk : in bit; n : in natural);
end entity;
architecture rtl of top is
  signal q : bit;
begin
  p : postponed process
    variable v : bit := q;
  begin
    outer : for i in 0 to n loop
      next outer when v = '1';
      while true loop
        exit;
      end loop;
    end loop;
    case? q is
      when '1' => v := '0';
      when others => null;
    end case?;
    case n is
      when 1 | 3 to 4 => v := '0';
      when others => null;
    end case;
    q <= force out v;
    q <= release;
    wait on clk until clk = '1' for 1 ns;
    assert false report "a" severity note;
    report "b";
  end process;
end architecture;
