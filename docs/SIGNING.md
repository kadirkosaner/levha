# Code signing

Releases are built by [the Release workflow](../.github/workflows/release.yml) on GitHub-hosted runners. It can have `Levha.exe` signed by [SignPath Foundation](https://signpath.org), which signs open-source programs free of charge. The signing steps are skipped until the settings below exist, so releases work with or without them.

## Applying

1. Turn on two-factor authentication for the GitHub account.
2. Fill in the form at <https://signpath.org/apply>. The project page is the repository, the download page is its Releases page, and the code signing policy is the section of that name in the [README](../README.md#code-signing-policy).
3. SignPath reviews the project and may decline: it asks for "a certain verifiable reputation".

## After being accepted

In SignPath:

1. Add the predefined trusted build system **GitHub.com** and link it to the project.
2. Create the project with the slug `levha` and a signing policy with the slug `release-signing`.
3. Use this artifact configuration, which signs the program only if its metadata is Levha's:

   ```xml
   <artifact-configuration xmlns="http://signpath.io/artifact-configuration/v1">
     <zip-file>
       <pe-file path="Levha.exe" product-name="Levha">
         <authenticode-sign/>
       </pe-file>
     </zip-file>
   </artifact-configuration>
   ```

4. Create an API token for a user who may submit signing requests.

In the GitHub repository, under **Settings → Secrets and variables → Actions**:

| Kind | Name | Value |
| --- | --- | --- |
| Variable | `SIGNPATH_ORGANIZATION_ID` | The organization ID SignPath shows |
| Secret | `SIGNPATH_API_TOKEN` | The API token |

From then on, publishing a release sends the program to SignPath and waits up to three hours for the request to be approved there. The workflow fails, and attaches nothing, if the signature isn't valid. The SHA-256 file is made from the signed program.
