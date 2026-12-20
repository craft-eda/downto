-- Lane 0 feeds the coarse power estimate and must clip instead of wrapping.
-- The binding to mac_unit(rtl) is already made inside the generate, so this
-- configuration only revises the generics (incremental binding).
configuration mac_cluster_sat of mac_cluster is
  for structure
    for lane(0)
      for u : mac_c
        generic map (WIDTH => WIDTH, ACC_BITS => ACC_BITS, SATURATE => true);
      end for;
    end for;
  end for;
end configuration mac_cluster_sat;
