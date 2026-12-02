import json
with open(r'E:\AlZr\git\periodic-instruments\target\element-registry-snapshot.json', 'r') as f:
    data = json.load(f)

# Check all radioactive elements emission_color
radioactive = [e for e in data if e['is_radioactive']]
print('All radioactive elements:')
for e in radioactive:
    print('  Z={:3d} {}: half_life={}, emission_color={}, is_radioactive={}'.format(
        e['atomic_number'], e['symbol'], e['half_life'], e['emission_color'], e['is_radioactive']))

print()

# Check elements with emission_color = 'None' (string)
none_colors = [e for e in data if e['emission_color'] == 'None']
print('Elements with emission_color = "None" (string):')
for e in none_colors:
    print('  Z={:3d} {}: is_radioactive={}'.format(e['atomic_number'], e['symbol'], e['is_radioactive']))

print()

# Check elements with emission_color = null
null_colors = [e for e in data if e['emission_color'] is None]
print('Elements with emission_color = null:')
for e in null_colors:
    print('  Z={:3d} {}: is_radioactive={}'.format(e['atomic_number'], e['symbol'], e['is_radioactive']))