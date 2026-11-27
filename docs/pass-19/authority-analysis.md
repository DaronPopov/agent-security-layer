# Authority analysis

The installed Docker socket permits the operator to run the existing stock test profile. It stays outside the production container, and it was not used as a surrogate for system-manager or host provisioning authority. No privileged launcher was executed. The dedicated runtime spec records the missing authority explicitly.

Protected workload experiments run in independently named user scopes. Their caps and process identities are read back within each worker, and the harness checks disjoint paths from the stock ASL container. The synthetic host OOM control is a trusted operator fixture in a separate transient user scope. Host fixtures share the experiment user's credentials. Their behavior supports coexistence and lifecycle evidence without proving hostile same-UID isolation on the host.

For the dedicated profile, a successful v1 in-container check is necessary. The external operator must still verify exact image and runtime identity, effective ancestor limits, exclusive ownership, namespace scope, policy provenance and the absence of writable aliases. A launch record must say who established each fact and bound it to the same invocation.
