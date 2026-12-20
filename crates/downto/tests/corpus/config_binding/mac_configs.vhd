-- Configurations of the dot-product engine: one per adder architecture and
-- one selecting the behavioural architecture.
configuration mac_ripple of mac_engine is
  for structural
    for chain
      for all : add_comp
        use entity work.adder(ripple)
          generic map (WIDTH => N)
          port map (x => p, y => q, cin => open, sum => total, cout => open);
      end for;
    end for;
  end for;
end configuration mac_ripple;

configuration mac_fast of mac_engine is
  for structural
    for chain
      for add_i : add_comp
        use entity work.adder(lookahead)
          generic map (WIDTH => N)
          port map (x => p, y => q, sum => total, cout => open);
      end for;
    end for;
  end for;
end configuration mac_fast;

configuration mac_reference of mac_engine is
  for behavioural
  end for;
end configuration mac_reference;
