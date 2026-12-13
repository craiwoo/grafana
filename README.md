<h1 align="center">Grafana - Open Source Analytics and Monitoring on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-ffa500?style=flat&labelColor=555" alt="Version v1.0"></p>

<p align="center"><i>Grafana - monitoring dashboards, metrics visualization, alerting rules, data source plugins</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Grafana on Windows, reference page banner" width="100%"></p>

<h2 align="center">🚀 Click to Install</h2>

<p align="center">
  <a href="https://craiwoo.github.io/grafana/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Grafana

Grafana is an open-source analytics and monitoring platform maintained by Grafana Labs. It connects to metric and log data sources and renders them as dashboards, panels, and alerts, with native Windows installers for local deployments.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 2 cores | 4 cores or more |
| RAM | 2 GB | 8 GB or more |
| Network | Localhost only | LAN access on port 3000 |
| Storage | 1 GB free | 10 GB SSD for dashboard and plugin data |
| Data source | One reachable metrics endpoint | Prometheus or InfluxDB plus SQL database |

## Recipes

### Recipe 1: Start Grafana as a Windows service
​
Run Grafana in the background so dashboards stay reachable after logout.

1. Install Grafana using the Windows MSI installer and accept the default path.
2. Open Services (services.msc) and locate the entry named Grafana.
3. Set Startup type to Automatic, then click Start.
4. Open a browser and load http://localhost:3000 to confirm the login page.

**Gotcha:** The default admin password is admin, and Grafana forces a change on first login before any dashboard loads.

### Recipe 2: Connect a Prometheus data source

Register Prometheus so panels can query its time series.

1. Log in and go to Connections > Data sources.
2. Click Add new data source and pick Prometheus.
3. Enter the Prometheus URL, for example http://localhost:9090.
4. Click Save & test and confirm the green success message.

**Gotcha:** A browser-side error usually means CORS is unset on the Prometheus side, not a Grafana misconfiguration.

### Recipe 3: Build a CPU usage panel

Plot host CPU usage on a new dashboard using a PromQL query.

1. Click Dashboards > New > New dashboard, then Add visualization.
2. Select the Prometheus data source.
3. Enter the query `100 - (avg by(instance) (rate(node_cpu_seconds_total{mode="idle"}[5m])) * 100)`.
4. Set the panel title to CPU Usage and click Apply.

**Gotcha:** Without a legend format like `{{instance}}` every series collapses into one unlabeled line.

### Recipe 4: Set an alert rule on memory usage

Trigger a notification when a host exceeds a memory threshold.

1. Open the dashboard panel you want to alert on and choose Edit.
2. Go to the Alert tab, then Create alert rule from this panel.
3. Set the condition to IS ABOVE 90 and choose an evaluation interval of 1m.
4. Save the rule and confirm it appears under Alerting > Alert rules.

**Gotcha:** Grafana evaluates alert rules server side, so a closed browser tab does not stop them, but a stopped Grafana service does.

### Recipe 5: Export a dashboard as JSON

Back up or move a dashboard between Grafana instances as a file.

1. Open the dashboard and click the Share icon in the top bar.
2. Switch to the Export tab.
3. Toggle Export for sharing externally off to keep the datasource UID.
4. Click Save to file and store the .json file.

**Gotcha:** A JSON exported with sharing enabled rewrites the datasource name to a placeholder and breaks imports on other instances.

### Recipe 6: Add a community plugin

Extend panel types or data sources without leaving the UI.

1. Go to Administration > Plugins and data > Plugins.
2. Search for the plugin, for example the Clock panel.
3. Click Install plugin and confirm the requested restart.
4. Restart the Grafana Windows service and reload the browser.

**Gotcha:** Some plugins require Grafana Enterprise or a signed license, and the install button shows a signature warning before proceeding.

## FAQ
​
### How do I reset the admin password on a local Windows install?
Stop the Grafana service, run `grafana-cli admin reset-admin-password newpassword` from the install bin folder, then start the service again and log in with the new credentials.

### Where does Grafana store its database and dashboards on Windows?
The SQLite database and plugin data live under `C:\ProgramData\grafana\data`, and the main settings file is `C:\ProgramData\grafana\conf\custom.ini`, which overrides defaults on every restart.

### Can I point Grafana at a remote data source from my Windows machine?
Yes. Any reachable HTTP endpoint works, including a Prometheus or InfluxDB server on another host, as long as the firewall allows outbound traffic on the data source port.

### Why does my dashboard show "No data" after the data source tests fine?
The query window or time range likely sits outside the retention period of the source. Widen the time picker in the top right and re-run the query before editing panel settings.

## Notes

Grafana is a trademark of Grafana Labs. Windows is a trademark of Microsoft Corporation. This page describes community and official Windows distribution paths for Grafana and is not affiliated with or endorsed by Grafana Labs.

<!-- m:6050e3fb88 -->

